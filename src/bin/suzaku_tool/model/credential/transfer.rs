//! Interactive, offline QR transfer. GTK runs in a separate process. Its pipe
//! carries camera pixels, comparison codes, the reviewed URL and QR modules,
//! never a credential, a private key or the user's model environment.
use super::{KeyringSlot, describe, describe_pair};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use suzaku_map::{
    data::{
        files::{self, DataLease},
        paths::xdg_home,
    },
    model::pairing::{Invitation, Receiver, check_target, fingerprint, qr},
};

const UI: &str =
    "Pairing UI unavailable. Use an Ubuntu desktop with Python 3, GTK 3 and PyGObject.";
const CANCEL: &str = "Pairing canceled, expired or no matching code was scanned.";
const LOG: &str = "Local sharing history unavailable.";
const KEEP: usize = 50;

fn dialog(request: Value) -> Result<Child, String> {
    let mut cmd = Command::new("/usr/bin/python3");
    cmd.env_clear();
    for var in [
        "HOME",
        "LANG",
        "LANGUAGE",
        "LC_ALL",
        "LC_MESSAGES",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
        "XAUTHORITY",
        "XDG_SESSION_TYPE",
    ] {
        if let Some(value) = std::env::var_os(var) {
            cmd.env(var, value);
        }
    }
    let mut child = cmd
        .args(["-I", "-B", "-c", include_str!("pair_ui.py")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| UI)?;
    if writeln!(child.stdin.as_mut().unwrap(), "{request}").is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return Err(UI.into());
    }
    Ok(child)
}

fn confirmed(request: Value) -> Result<(), String> {
    match dialog(request)?.wait().map_err(|_| UI)?.code() {
        Some(0) => Ok(()),
        Some(2) => Err(CANCEL.into()),
        _ => Err(UI.into()),
    }
}

fn scan(expires: u64) -> Result<String, String> {
    let mut child = dialog(json!({"mode":"scan", "expires":expires}))?;
    let mut stream = child.stdout.take().unwrap();
    let mut image = vec![0u8; 640 * 480];
    let mut result = None;
    while stream.read_exact(&mut image).is_ok() {
        result = qr::scan(640, 480, &image);
        image.fill(0);
        if result.is_some() || !unix_time().is_ok_and(|now| now < expires) {
            break;
        }
        if child.stdin.as_mut().unwrap().write_all(b".").is_err() {
            break;
        }
    }
    image.fill(0);
    drop(child.stdin.take());
    drop(stream);
    let status = child.wait().map_err(|_| UI)?;
    if status.code() == Some(1) {
        return Err(UI.into());
    }
    result.ok_or_else(|| CANCEL.into())
}

fn show_request(mode: &str, frame: &str, expires: u64) -> Result<Value, String> {
    let matrix = qr::modules(frame).map_err(describe_pair)?;
    Ok(
        json!({"mode":mode, "code":fingerprint(frame), "expires":expires,
        "edge":matrix.len().isqrt(), "pixels":STANDARD.encode(matrix)}),
    )
}

pub(super) fn receive(name: &str) -> Result<(), String> {
    confirmed(json!({"mode":"start-import"}))?;
    let receiver = Receiver::begin().map_err(describe_pair)?;
    let invite = receiver.invitation();
    let expires = invite.expires();
    confirmed(show_request("invite", invite.frame(), expires)?)?;
    let frame = scan(expires)?;
    let pending = receiver.review(&frame).map_err(describe_pair)?;
    confirmed(
        json!({"mode":"import", "target":pending.endpoint(), "code":fingerprint(&frame),
        "expires":expires, "slot":name}),
    )?;
    let endpoint = pending.endpoint().to_owned();
    KeyringSlot::import(name, pending).map_err(describe)?;
    println!(
        "Imported for {endpoint} as keyring:{name}. Model settings unchanged. Select --keyring {name} for this exact endpoint."
    );
    Ok(())
}

pub(super) fn share(slot: &KeyringSlot, endpoint: &str) -> Result<(), String> {
    check_target(endpoint).map_err(describe_pair)?;
    confirmed(json!({"mode":"start-share", "target": endpoint}))?;
    let frame = scan(unix_time()? + 180)?;
    let invite = Invitation::parse(&frame).map_err(describe_pair)?;
    invite.check_target(endpoint).map_err(describe_pair)?;
    let code = fingerprint(&frame);
    confirmed(json!({"mode":"share", "target":endpoint, "code":code, "expires":invite.expires()}))?;
    let response = slot.seal_for(&invite).map_err(describe)?;
    let request = show_request("sealed", &response, invite.expires())?;
    // Never show a newly generated response unless the local record is durable.
    record(
        &history_path()?,
        ShareEvent {
            generated: unix_time()?,
            recipient: code,
            transfer: fingerprint(&response),
        },
    )?;
    confirmed(request)
}

fn unix_time() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .map_err(|_| CANCEL.into())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShareEvent {
    generated: u64,
    recipient: String,
    transfer: String,
}

fn history_path() -> Result<PathBuf, String> {
    let root = match std::env::var_os("SUZAKU_IME_CONFIG") {
        Some(file) => PathBuf::from(file)
            .parent()
            .filter(|p| p.is_absolute())
            .map(|p| p.join("credential-sharing")),
        None => xdg_home("XDG_STATE_HOME", ".local/state")
            .map(|p| p.join("suzaku-ime/credential-sharing")),
    }
    .ok_or(LOG)?;
    Ok(root.join("issued.json"))
}

fn read_history(path: &Path) -> Result<Vec<ShareEvent>, String> {
    let Some(raw) = files::read_optional(path, 16384).map_err(|_| LOG)? else {
        return Ok(vec![]);
    };
    let events: Vec<ShareEvent> = serde_json::from_str(&raw).map_err(|_| LOG)?;
    let valid = |code: &str| {
        code.len() == 14
            && code.bytes().enumerate().all(|(i, ch)| {
                if i == 4 || i == 9 {
                    ch == b' '
                } else {
                    ch.is_ascii_hexdigit()
                }
            })
    };
    if events.len() > KEEP
        || events
            .iter()
            .any(|e| !valid(&e.recipient) || !valid(&e.transfer))
    {
        return Err(LOG.into());
    }
    Ok(events)
}

fn record(path: &Path, event: ShareEvent) -> Result<(), String> {
    let _lease = DataLease::acquire(&path.with_extension("lock"), true)?;
    let mut events = read_history(path)?;
    events.insert(0, event);
    events.truncate(KEEP);
    files::atomic_write(path, &serde_json::to_vec(&events).map_err(|_| LOG)?)
        .map_err(|_| LOG.into())
}

pub(super) fn history(options: &[String]) -> Result<(), String> {
    let path = history_path()?;
    if options == ["--clear", "--yes"] {
        let _lease = DataLease::acquire(&path.with_extension("lock"), true)?;
        files::atomic_write(&path, b"[]").map_err(|_| LOG)?;
        println!("Local records cleared. Previously imported credentials remain valid.");
        return Ok(());
    }
    if !options.is_empty() {
        return Err(super::USAGE.into());
    }
    let events = read_history(&path)?;
    if std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return confirmed(json!({"mode":"history", "events":events}));
    }
    println!("QR codes generated locally. Import by the other device is unconfirmed.");
    for event in events {
        println!(
            "{} UTC (Unix) · {} → {}",
            event.generated, event.recipient, event.transfer
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn issue_history_is_private_bounded_and_never_contains_the_frames() {
        let root = std::env::temp_dir().join(format!(
            "suzaku-qr-history-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("issued.json");
        let example = "fixture-no-qr-material-in-history";
        for n in 0..=KEEP {
            record(
                &path,
                ShareEvent {
                    generated: n as u64,
                    recipient: fingerprint(example),
                    transfer: fingerprint(&format!("{example}{n}")),
                },
            )
            .unwrap();
        }
        let rows = read_history(&path).unwrap();
        assert_eq!(rows.len(), KEEP);
        assert_eq!(rows.first().unwrap().generated, KEEP as u64);
        assert_eq!(rows.last().unwrap().generated, 1);
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains(example));
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o077,
            0
        );
        std::fs::write(&path, raw.replace(&fingerprint(example), "untrusted text")).unwrap();
        assert!(read_history(&path).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
