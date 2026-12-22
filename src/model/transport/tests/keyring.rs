//! The real Secret Service and TLS fixture never use the user's desktop bus.
use super::*;
use crate::model::{
    ModelCredentialStatus,
    keyring::{KeyringError, KeyringSlot},
    pairing::Receiver,
};
use std::{io::Write, process::Command};

#[test]
fn keyring_access_requires_prior_cloud_consent_and_a_live_deadline() {
    let mut config = ModelProviderConfig {
        scope: ModelScope::Cloud,
        endpoint: "https://private.invalid/v1/chat/completions".into(),
        model: "synthetic".into(),
        api_key_env: Some("keyring:fixture".into()),
        ..Default::default()
    };
    assert_eq!(
        request(&config, "POST", None, Duration::ZERO),
        Err(PredictionError::CloudConsentRequired)
    );
    config.cloud_consent = true;
    assert_eq!(
        request(&config, "POST", None, Duration::ZERO),
        Err(PredictionError::Timeout)
    );
    let canceled = PredictionCancellation::default();
    canceled.cancel();
    assert_eq!(
        request_with_cancel(
            &config,
            "POST",
            None,
            Duration::from_secs(3),
            Some(&canceled)
        ),
        Err(PredictionError::Cancelled)
    );
    assert_eq!(
        crate::model::model_credential_status_with(&config, |_| panic!("no environment fallback")),
        ModelCredentialStatus::Invalid
    );
}

#[test]
#[ignore = "Ubuntu integration. Requires dbus-run-session, GNOME Keyring and private loopback TLS."]
fn isolated_secret_service_roundtrip() {
    const FLAG: &str = "SUZAKU_TEMP_KEYRING_CHILD";
    if std::env::var_os(FLAG).is_none() {
        let status = Command::new("dbus-run-session").env_clear().env("PATH","/usr/bin:/bin")
            .args(["--", "bash", "-euc", r#"
                umask 077
                home=$(mktemp -d /tmp/suzaku-keyring-test.XXXXXXXX)
                trap 'rm -rf -- "$home"' EXIT
                export HOME="$home" XDG_RUNTIME_DIR="$home/run" XDG_DATA_HOME="$home/data"
                export XDG_CONFIG_HOME="$home/config" XDG_CACHE_HOME="$home/cache"
                export SUZAKU_TEMP_KEYRING_CHILD="$home"
                mkdir "$XDG_RUNTIME_DIR"
                printf %s fixture-only | gnome-keyring-daemon --unlock --components=secrets --control-directory="$home/run/keyring" >/dev/null
                gnome-keyring-daemon --start --components=secrets --control-directory="$home/run/keyring" >/dev/null
                "$1" --ignored --exact model::transport::tests::keyring::isolated_secret_service_roundtrip
            "#, "fixture"])
            .arg(std::env::current_exe().unwrap()).status().unwrap();
        assert!(status.success());
        return;
    }
    let home = std::env::var("HOME").unwrap();
    assert!(home.starts_with("/tmp/suzaku-keyring-test."));
    assert_eq!(std::env::var(FLAG).unwrap(), home);
    assert_eq!(
        std::env::var("XDG_RUNTIME_DIR").unwrap(),
        format!("{home}/run")
    );
    assert!(
        std::env::var("DBUS_SESSION_BUS_ADDRESS")
            .unwrap()
            .starts_with("unix:")
    );

    let (endpoint, ca, server) = tls_server(move |mut stream| {
        for value in ["fixture-first", "fixture-second", "fixture-second"] {
            let request = test_server::read_request(&mut stream).unwrap();
            let expected = format!("authorization: bearer {value}");
            assert!(
                request
                    .lines()
                    .any(|line| line.eq_ignore_ascii_case(&expected))
            );
            stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\n{}",
                )
                .unwrap();
            stream.flush().unwrap();
        }
    });
    let mut config = ModelProviderConfig {
        scope: ModelScope::Cloud,
        endpoint: endpoint.clone(),
        model: "fixture".into(),
        api_key_env: Some("keyring:owner".into()),
        cloud_consent: true,
        ..Default::default()
    };
    let slot = KeyringSlot::new(&endpoint, "owner").unwrap();
    assert_eq!(slot.status(), ModelCredentialStatus::Missing);
    CLIENT.with(|slot| {
        *slot.borrow_mut() =
            Some(CloudTransport::new(client_builder().add_root_certificate(ca)).unwrap())
    });
    for key in [b"fixture-first".as_slice(), b"fixture-second"] {
        slot.set(key).unwrap();
        assert_eq!(slot.status(), ModelCredentialStatus::Present);
        assert_eq!(
            request(&config, "POST", Some("{}"), Duration::from_secs(3)),
            Ok("{}".into())
        );
    }
    assert_eq!(
        KeyringSlot::new(&format!("{endpoint}/other"), "owner")
            .unwrap()
            .status(),
        ModelCredentialStatus::Missing
    );
    let receiver = Receiver::begin().unwrap();
    let response = slot.seal_for(receiver.invitation()).unwrap();
    let pending = receiver.review(&response).unwrap();
    assert_eq!(pending.endpoint(), endpoint);
    KeyringSlot::import("guest", pending).unwrap();
    let guest = KeyringSlot::new(&endpoint, "guest").unwrap();
    assert_eq!(
        guest.seal_for(Receiver::begin().unwrap().invitation()),
        Err(KeyringError::Imported)
    );
    let receiver = Receiver::begin().unwrap();
    let response = slot.seal_for(receiver.invitation()).unwrap();
    assert_eq!(
        KeyringSlot::import("guest", receiver.review(&response).unwrap()),
        Err(KeyringError::Occupied)
    );
    slot.clear().unwrap();
    assert_eq!(slot.status(), ModelCredentialStatus::Missing);
    config.api_key_env = Some("keyring:guest".into());
    assert_eq!(
        request(&config, "POST", Some("{}"), Duration::from_secs(3)),
        Ok("{}".into())
    );
    server.join().unwrap();
    guest.clear().unwrap();
    assert_eq!(
        request(&config, "POST", Some("{}"), Duration::from_secs(3)),
        Err(PredictionError::MissingCredentials)
    );
}
