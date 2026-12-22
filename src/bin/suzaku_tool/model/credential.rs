//! Public slot names and controls only. No command accepts a literal credential,
//! prints one or copies it from another application's Secret Service entries.
use std::{
    io::{self, IsTerminal, Read},
    process::{Command, Stdio},
};
use suzaku_map::{
    ime::settings::ImeSettings,
    model::{
        ModelScope,
        keyring::{KeyringError, KeyringSlot, valid_slot},
        pairing::PairError,
    },
};
use zeroize::Zeroizing;

#[path = "credential/transfer.rs"]
mod transfer;

const USAGE: &str = "Use model credential set [--stdin], status, clear --yes, share, receive --keyring NAME or history [--clear --yes]. Never pass a token as an argument.";
const INPUT: &str =
    "Enter one complete token of 1–8192 visible ASCII characters. No credential was saved.";

pub(super) fn run(args: &[String]) -> Result<(), String> {
    let Some((verb, options)) = args.split_first() else {
        return Err(USAGE.into());
    };
    if verb == "history" {
        return transfer::history(options);
    }
    if verb == "receive" {
        let [flag, slot] = options else {
            return Err(USAGE.into());
        };
        if flag != "--keyring" || !valid_slot(slot) {
            return Err(USAGE.into());
        }
        return transfer::receive(slot);
    }
    let (piped, options) = match (verb.as_str(), options.split_first()) {
        ("set", Some((flag, rest))) if flag == "--stdin" => (true, rest),
        ("clear", Some((flag, rest))) if flag == "--yes" => (false, rest),
        ("set" | "status" | "share", _) => (false, options),
        _ => return Err(USAGE.into()),
    };
    let (endpoint, name) = match options {
        [] => {
            let provider = ImeSettings::load()?.provider;
            let name = provider.api_key_env.as_deref()
                .and_then(|v| v.strip_prefix("keyring:"))
                .filter(|_| provider.scope == ModelScope::Cloud)
                .ok_or("Choose a cloud endpoint and --keyring NAME first, or specify both --endpoint and --keyring.")?;
            (provider.endpoint, name.to_owned())
        }
        [a, url, b, slot] if a == "--endpoint" && b == "--keyring" => (url.clone(), slot.clone()),
        [a, slot, b, url] if a == "--keyring" && b == "--endpoint" => (url.clone(), slot.clone()),
        _ => return Err(USAGE.into()),
    };
    let slot = KeyringSlot::new(&endpoint, &name).map_err(describe)?;
    match verb.as_str() {
        "set" => {
            eprintln!("Store or replace keyring:{name} for {endpoint}");
            let key = read_token(piped)?;
            slot.set(&key).map_err(describe)?;
            println!("Credential saved and read back. Cloud settings unchanged.");
        }
        "status" => {
            let status = slot.status();
            println!("keyring:{name} · {}", status.id());
            if !status.is_usable() {
                return Err("Credential unavailable. No model was contacted.".into());
            }
        }
        "clear" => {
            slot.clear().map_err(describe)?;
            println!("Local entry removed. Revoke at the provider to disable existing copies.");
        }
        "share" => return transfer::share(&slot, &endpoint),
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn read_token(piped: bool) -> Result<Zeroizing<Vec<u8>>, String> {
    if piped {
        if io::stdin().is_terminal() {
            return Err(
                "Refusing visible terminal input. Omit --stdin for a hidden prompt.".into(),
            );
        }
        return one_line(io::stdin().lock());
    }
    if !io::stdin().is_terminal() {
        return Err(
            "Use an interactive terminal or explicitly pipe a single value with --stdin.".into(),
        );
    }
    let output = Command::new("/usr/bin/systemd-ask-password")
        .args(["--echo=no", "--timeout=90", "Suzaku model API token"])
        .env_clear()
        .stdin(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|_| "Hidden credential prompt unavailable.")?;
    let key = Zeroizing::new(output.stdout);
    if !output.status.success() {
        return Err("Credential entry canceled.".into());
    }
    one_line(&key[..])
}

fn one_line(input: impl Read) -> Result<Zeroizing<Vec<u8>>, String> {
    let mut bytes = Zeroizing::new(Vec::with_capacity(8195));
    input
        .take(8195)
        .read_to_end(&mut bytes)
        .map_err(|_| INPUT)?;
    if bytes.ends_with(b"\n") {
        bytes.pop();
        if bytes.ends_with(b"\r") {
            bytes.pop();
        }
    }
    if !(1..=8192).contains(&bytes.len()) || !bytes.iter().all(u8::is_ascii_graphic) {
        return Err(INPUT.into());
    }
    Ok(bytes)
}

fn describe(error: KeyringError) -> &'static str {
    match error {
        KeyringError::Locked => "Unlock the default desktop keyring first.",
        KeyringError::Missing => "No credential for this slot and exact HTTPS endpoint.",
        KeyringError::Invalid => "Invalid slot, endpoint or credential record.",
        KeyringError::Ambiguous => {
            "Duplicate matching records. Resolve them in the desktop keyring first."
        }
        KeyringError::Imported => "An imported credential cannot be shared again.",
        KeyringError::Occupied => {
            "This slot already exists. Choose a new name for the imported credential."
        }
        KeyringError::Unavailable | KeyringError::Unconfirmed => {
            "Secret Service unavailable or operation unconfirmed. Check the default keyring and status."
        }
        KeyringError::Pair(error) => describe_pair(error),
    }
}

fn describe_pair(error: PairError) -> &'static str {
    match error {
        PairError::Restricted => "This provider requires individual keys. Sharing is unavailable.",
        PairError::TooLarge => "This credential and URL exceed one QR code. Nothing was truncated.",
        PairError::Expired => "Pairing expired. Check both clocks and start a new pairing.",
        PairError::Invalid | PairError::Unavailable => {
            "Invalid QR or pairing unavailable. Start again on both devices."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_single_token_accepts_one_optional_line_ending() {
        for valid in ["fixture", "fixture\n", "fixture\r\n"] {
            assert!(one_line(valid.as_bytes()).unwrap().as_slice() == b"fixture");
        }
        assert!(one_line([vec![b'x'; 8192], b"\r\n".to_vec()].concat().as_slice()).is_ok());
        for invalid in [
            "",
            " ",
            "fixture ",
            "fixture\n\n",
            "fixture\0",
            "fixture\r",
            &"x".repeat(8193),
        ] {
            assert!(one_line(invalid.as_bytes()).is_err());
        }
    }

    #[test]
    fn unknown_controls_do_not_echo_literals_or_prompt() {
        for args in [
            vec!["set", "SYNTHETIC_LITERAL"],
            vec!["clear", "SYNTHETIC_LITERAL"],
            vec!["receive", "--keyring", "SYNTHETIC_LITERAL"],
            vec!["share", "--yes", "SYNTHETIC_LITERAL"],
        ] {
            let args = args.into_iter().map(str::to_string).collect::<Vec<_>>();
            assert!(!run(&args).unwrap_err().contains("SYNTHETIC_LITERAL"));
        }
    }
}
