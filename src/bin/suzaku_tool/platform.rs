//! Explicit, read-only platform commissioning. No login, token input, generation,
//! IME IPC, browser launch or persistent setting is reachable from this command.

use std::{fs::File, io::Read, net::IpAddr, path::PathBuf, time::Duration};

use serde_json::{Value, json};
use suzaku_map::{
    prediction::PredictionCancellation,
    shared_services::platform::{
        CALLBACK_URI, LAN_CLIENT_ID, LAN_ISSUER, PREVIEW_VERSION, REGISTRATION_PROFILE,
        discovery::Discovery,
        https::{HttpsConfig, HttpsTransport},
        registered_client_id,
        wire::{self, ResponseHeaders},
    },
};

const MAX_CA_BYTES: u64 = 256 * 1024;
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

enum Command {
    Help,
    CallbackCheck,
    Probe {
        issuer: String,
        ca: PathBuf,
        connect_ip: Option<IpAddr>,
    },
}

pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok(report) => {
            println!("{report}");
            0
        }
        Err(error) => {
            eprintln!("{}", json!({"ok": false, "error": error}));
            1
        }
    }
}

fn dispatch(args: &[String]) -> Result<Value, String> {
    match parse_args(args)? {
        Command::Help => Ok(json!({
            "usage": [
                "suzaku_tool platform callback-check",
                "suzaku_tool platform probe --ca PUBLIC_CA_PEM [--connect-ip IP] [--issuer HTTPS_ORIGIN]"
            ],
            "preview": PREVIEW_VERSION,
            "registration_profile": REGISTRATION_PROFILE,
            "callback_url": CALLBACK_URI,
            "issuer": LAN_ISSUER,
            "client_id": LAN_CLIENT_ID,
            "oidc_scopes": ["openid"],
            "token_endpoint_auth_method": "none",
            "refresh_tokens_enabled": false,
            "client_registration": "registered; platform public receipt 2026-12-02",
            "authenticated": false,
            "scope": "Read-only discovery, capabilities and anonymous permissions. No login, text, credentials, model calls, browser or persistent changes. Explicit CA and optional address override apply only to this process."
        })),
        Command::CallbackCheck => {
            suzaku_map::shared_services::platform::callback_check()
                .map_err(|error| error.to_string())?;
            Ok(json!({
                "ok": true,
                "version": env!("CARGO_PKG_VERSION"),
                "preview": PREVIEW_VERSION,
                "callback_url": CALLBACK_URI,
                "fixed_loopback_bind": "passed; listener released",
                "issuer": LAN_ISSUER,
                "client_id": LAN_CLIENT_ID,
                "oidc_scopes": ["openid"],
                "token_endpoint_auth_method": "none",
                "client_registration": "registered; platform public receipt 2026-12-02",
                "authenticated": false,
                "login_started": false
            }))
        }
        Command::Probe {
            issuer,
            ca,
            connect_ip,
        } => probe(&issuer, ca, connect_ip),
    }
}

fn probe(issuer: &str, ca: PathBuf, connect_ip: Option<IpAddr>) -> Result<Value, String> {
    let mut bytes = Vec::new();
    File::open(ca)
        .map_err(|_| "Cannot open the explicit public CA file")?
        .take(MAX_CA_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Cannot read the explicit public CA file")?;
    if bytes.len() as u64 > MAX_CA_BYTES {
        return Err("Public CA file is too large".into());
    }
    let mut config = HttpsConfig::new(issuer)
        .map_err(|error| error.to_string())?
        .with_public_ca_pem(bytes)
        .map_err(|error| error.to_string())?;
    if let Some(ip) = connect_ip {
        config = config.with_connect_ip(ip);
    }
    let transport = HttpsTransport::new(config).map_err(|error| error.to_string())?;
    let cancellation = PredictionCancellation::default();
    let discovery_response = transport
        .get(
            "/.well-known/openid-configuration",
            None,
            PROBE_TIMEOUT,
            Some(&cancellation),
        )
        .map_err(|error| error.to_string())?;
    if discovery_response.status != 200 {
        return Err("Discovery did not return HTTP 200".into());
    }
    let discovery =
        Discovery::parse(&discovery_response.body, issuer).map_err(|error| error.to_string())?;
    let response = transport
        .get(
            "/inference/v1/capabilities",
            None,
            PROBE_TIMEOUT,
            Some(&cancellation),
        )
        .map_err(|error| error.to_string())?;
    let capabilities = wire::parse_capabilities(
        response.status,
        ResponseHeaders {
            request_id: response.request_id.as_deref(),
            cache_control: response.cache_control.as_deref(),
        },
        &response.body,
    )
    .map_err(|error| error.to_string())?;
    let response = transport
        .get(
            "/inference/v1/permissions",
            None,
            PROBE_TIMEOUT,
            Some(&cancellation),
        )
        .map_err(|error| error.to_string())?;
    // Anonymous success is never treated as an authenticated session. The parser
    // must validate the error envelope and correlation headers, not just its 401.
    let anonymous = wire::parse_permissions(
        response.status,
        ResponseHeaders {
            request_id: response.request_id.as_deref(),
            cache_control: response.cache_control.as_deref(),
        },
        &response.body,
        issuer,
        "anonymous",
    );
    let correlation = match anonymous {
        Err(wire::WireError::Gateway(failure))
            if response.status == 401
                && failure.code == wire::GatewayCode::AuthenticationRequired =>
        {
            failure.request_id
        }
        _ => {
            return Err(
                "Anonymous permissions did not return the required authentication error".into(),
            );
        }
    };
    Ok(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "preview": PREVIEW_VERSION,
        "issuer": discovery.issuer,
        "https_certificate_validation": "passed",
        "resolution": if connect_ip.is_some() {"explicit process-scoped address"} else {"system resolver"},
        "environment_proxy": "not inherited; this does not bypass TUN routing",
        "discovery_status": 200,
        "capabilities_status": 200,
        "execution_mode": match capabilities.execution_mode {
            wire::ExecutionMode::Disabled => "disabled",
            wire::ExecutionMode::Synthetic => "synthetic",
            wire::ExecutionMode::Live => "live",
        },
        "upstream_calls_enabled": capabilities.upstream_calls_enabled,
        "candidates_enabled": capabilities.tasks.candidates.enabled,
        "translations_enabled": capabilities.tasks.translations.enabled,
        "anonymous_permissions_status": 401,
        "anonymous_correlation_id": correlation,
        "client_id": registered_client_id(issuer),
        "client_registration": if registered_client_id(issuer).is_some() {
            "registered; platform public receipt 2026-12-02"
        } else {"not configured for this issuer"},
        "registration_verified_by_probe": false,
        "authenticated": false,
        "generation_requests_sent": 0,
        "system_browser_verified": false
    }))
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None => return Ok(Command::Help),
        Some("help" | "--help" | "-h") if args.len() == 1 => return Ok(Command::Help),
        Some("callback-check") if args.len() == 1 => return Ok(Command::CallbackCheck),
        Some("probe") => {}
        _ => return Err("Expected platform callback-check or probe; see platform --help".into()),
    }
    let mut issuer = None;
    let mut ca = None;
    let mut connect_ip = None;
    let mut remaining = &args[1..];
    while let [flag, value, rest @ ..] = remaining {
        match flag.as_str() {
            "--issuer" if issuer.is_none() => issuer = Some(value.clone()),
            "--ca" if ca.is_none() && !value.is_empty() => ca = Some(PathBuf::from(value)),
            "--connect-ip" if connect_ip.is_none() => {
                connect_ip = Some(value.parse().map_err(|_| "Invalid platform connect IP")?);
            }
            _ => return Err("Unknown or duplicate platform probe option".into()),
        }
        remaining = rest;
    }
    if !remaining.is_empty() {
        return Err("Platform probe option is missing a value".into());
    }
    Ok(Command::Probe {
        issuer: issuer.unwrap_or_else(|| LAN_ISSUER.into()),
        ca: ca.ok_or("Platform probe requires an explicit public --ca file")?,
        connect_ip,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(values: &[&str]) -> Result<Command, String> {
        parse_args(
            &values
                .iter()
                .map(|value| (*value).into())
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn probe_requires_explicit_ca_and_rejects_credential_or_generation_options() {
        assert!(parse(&["probe"]).is_err());
        for option in ["--token", "--client-id", "--text", "--model", "--insecure"] {
            assert!(parse(&["probe", "--ca", "public.crt", option, "value"]).is_err());
        }
        assert!(matches!(
            parse(&["callback-check"]),
            Ok(Command::CallbackCheck)
        ));
        assert!(matches!(
            parse(&[
                "probe",
                "--ca",
                "public.crt",
                "--connect-ip",
                "192.168.1.50"
            ]),
            Ok(Command::Probe { .. })
        ));
    }

    #[test]
    fn duplicate_missing_and_unknown_probe_arguments_fail_without_network() {
        assert!(parse(&["probe", "--ca"]).is_err());
        assert!(parse(&["probe", "--ca", "a", "--ca", "b"]).is_err());
        assert!(parse(&["probe", "--ca", "a", "--connect-ip", "not-an-ip"]).is_err());
        assert!(parse(&["login"]).is_err());
        assert!(parse(&["callback-check", "--port", "43822"]).is_err());
    }

    #[test]
    fn registered_public_configuration_is_not_reported_as_authentication() {
        let help = dispatch(&["--help".into()]).unwrap();
        assert_eq!(help["issuer"], LAN_ISSUER);
        assert_eq!(help["client_id"], LAN_CLIENT_ID);
        assert_eq!(help["authenticated"], false);
        assert_eq!(help["oidc_scopes"], json!(["openid"]));
        assert_eq!(help["token_endpoint_auth_method"], "none");
        assert_eq!(help["refresh_tokens_enabled"], false);
        assert_eq!(help["callback_url"], CALLBACK_URI);
        assert_eq!(registered_client_id("https://other.example.invalid"), None);
    }
}
