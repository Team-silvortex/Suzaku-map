//! Offline assistant configuration tools. Only `check FILE` reads a file; no
//! command discovers configuration, reads credentials, sends model requests or
//! changes IME settings.

use std::{io, path::Path};

use serde_json::{Value, json};
use suzaku_map::{assistant::AssistantConfig, data::files::read_optional};

const MAX_CONFIG_BYTES: usize = 16 * 1024;
const INVALID_ARGUMENTS: &str = "Expected assistant help, template or check FILE";
const INVALID_CONFIG: &str = "Assistant configuration could not be checked";

enum Command<'a> {
    Help,
    Template,
    Check(&'a Path),
}

pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok(report) => {
            println!("{report}");
            0
        }
        Err(error) => {
            eprintln!("{}", json!({"syntax_valid": false, "error": error}));
            1
        }
    }
}

fn dispatch(args: &[String]) -> Result<Value, &'static str> {
    dispatch_with_reader(args, read_optional)
}

fn dispatch_with_reader(
    args: &[String],
    mut read: impl FnMut(&Path, usize) -> io::Result<Option<String>>,
) -> Result<Value, &'static str> {
    match parse_args(args)? {
        Command::Help => Ok(json!({
            "usage": [
                "suzaku_tool assistant help",
                "suzaku_tool assistant template",
                "suzaku_tool assistant check FILE"
            ],
            "scope": "Offline configuration syntax only. Template prints disabled defaults. Check reads only the explicit file, up to 16384 bytes. No settings are applied, credentials read, authentication checked or model requests sent.",
            "gui_connected": false,
            "model_requests_sent": 0
        })),
        Command::Template => Ok(AssistantConfig::default().to_json()),
        Command::Check(path) => {
            let contents = read(path, MAX_CONFIG_BYTES)
                .map_err(|_| INVALID_CONFIG)?
                .ok_or(INVALID_CONFIG)?;
            let config = AssistantConfig::from_json(&contents).map_err(|_| INVALID_CONFIG)?;
            Ok(json!({
                "syntax_valid": true,
                "enabled": config.enabled,
                "connection_configured": config.connection.is_some(),
                "cloud_consent": config.cloud_consent,
                "gui_connected": false,
                "model_requests_sent": 0
            }))
        }
    }
}

fn parse_args(args: &[String]) -> Result<Command<'_>, &'static str> {
    match args {
        [] => Ok(Command::Help),
        [action] if matches!(action.as_str(), "help" | "--help" | "-h") => Ok(Command::Help),
        [action] if action == "template" => Ok(Command::Template),
        [action, path] if action == "check" && !path.is_empty() => {
            Ok(Command::Check(Path::new(path)))
        }
        _ => Err(INVALID_ARGUMENTS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn check_args(path: &Path) -> Vec<String> {
        vec!["check".into(), path.to_str().unwrap().into()]
    }

    fn no_read(_: &Path, _: usize) -> io::Result<Option<String>> {
        panic!("this command must not read a configuration file");
    }

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            for _ in 0..100 {
                let path = std::env::temp_dir().join(format!(
                    "suzaku-assistant-cli-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                let mut directory = fs::DirBuilder::new();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::DirBuilderExt;
                    directory.mode(0o700);
                }
                match directory.create(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("cannot create private test directory: {error}"),
                }
            }
            panic!("cannot allocate private test directory");
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove only the owned test directory");
        }
    }

    #[test]
    fn default_and_help_aliases_do_not_read_configuration() {
        for values in [vec![], vec!["help"], vec!["--help"], vec!["-h"]] {
            let report = dispatch_with_reader(&args(&values), no_read).unwrap();
            assert_eq!(report["usage"].as_array().unwrap().len(), 3);
            assert_eq!(report["gui_connected"], false);
            assert_eq!(report["model_requests_sent"], 0);
        }
    }

    #[test]
    fn template_is_disabled_defaults_and_does_not_read_configuration() {
        let template = dispatch_with_reader(&args(&["template"]), no_read).unwrap();
        assert_eq!(template, AssistantConfig::default().to_json());
        assert_eq!(template["enabled"], false);
        assert!(template["connection"].is_null());
        assert_eq!(template["cloud_consent"], false);
        assert!(AssistantConfig::from_json(&template.to_string()).is_ok());
    }

    #[test]
    fn unknown_or_extra_arguments_are_rejected_before_reading() {
        for values in [
            vec!["check"],
            vec!["check", ""],
            vec!["check", "private-path", "extra"],
            vec!["help", "private-path"],
            vec!["template", "private-path"],
            vec!["configure"],
            vec!["--unknown-private-value"],
        ] {
            assert_eq!(
                dispatch_with_reader(&args(&values), no_read).unwrap_err(),
                INVALID_ARGUMENTS
            );
        }
    }

    #[test]
    fn check_reads_only_the_explicit_file_and_reports_only_syntax_flags() {
        let path = Path::new("synthetic-explicit-file.json");
        let mut input = AssistantConfig::default().to_json();
        input["enabled"] = json!(true);
        input["cloud_consent"] = json!(false);
        input["connection"] = json!({
            "scope": "local",
            "protocol": "ollama",
            "endpoint": "http://127.0.0.1:11434/api/chat",
            "model": "synthetic-model",
            "api_key_env": null
        });
        let report = dispatch_with_reader(&check_args(path), |actual_path, limit| {
            assert_eq!(actual_path, path);
            assert_eq!(limit, 16 * 1024);
            Ok(Some(input.to_string()))
        })
        .unwrap();
        assert_eq!(
            report,
            json!({
                "syntax_valid": true,
                "enabled": true,
                "connection_configured": true,
                "cloud_consent": false,
                "gui_connected": false,
                "model_requests_sent": 0
            })
        );
    }

    #[test]
    fn invalid_json_unknown_fields_and_raw_keys_fail_without_echoing_input() {
        let mut unknown = AssistantConfig::default().to_json();
        unknown["unknown-private-field"] = json!("SYNTHETIC_PRIVATE_VALUE");
        let mut raw_key = AssistantConfig::default().to_json();
        raw_key["connection"] = json!({
            "scope": "local",
            "protocol": "ollama",
            "endpoint": "http://127.0.0.1:11434/api/chat",
            "model": "synthetic-model",
            "api_key_env": null,
            "api_key": "SYNTHETIC_PRIVATE_KEY"
        });
        for contents in [
            "{SYNTHETIC_PRIVATE_INVALID_JSON".to_owned(),
            "[]".to_owned(),
            "{}".to_owned(),
            unknown.to_string(),
            raw_key.to_string(),
        ] {
            let error =
                dispatch_with_reader(&args(&["check", "SYNTHETIC_PRIVATE_PATH"]), |_, _| {
                    Ok(Some(contents.clone()))
                })
                .unwrap_err();
            assert_eq!(error, INVALID_CONFIG);
            assert!(!error.contains("SYNTHETIC_PRIVATE"));
            assert!(!error.contains("127.0.0.1"));
        }
    }

    #[test]
    fn missing_non_regular_oversized_and_non_utf8_files_share_a_redacted_failure() {
        let fixture = Fixture::new();
        let path = fixture.0.join("SYNTHETIC_PRIVATE_CONFIG");
        for input in [vec![b'x'; MAX_CONFIG_BYTES + 1], vec![0xff]] {
            fs::write(&path, input).unwrap();
            assert_eq!(dispatch(&check_args(&path)).unwrap_err(), INVALID_CONFIG);
        }
        for target in [
            fixture.0.join("SYNTHETIC_MISSING_CONFIG"),
            fixture.0.clone(),
        ] {
            assert_eq!(dispatch(&check_args(&target)).unwrap_err(), INVALID_CONFIG);
        }
        let valid = AssistantConfig::default().to_json().to_string();
        let padded = format!("{valid}{}", " ".repeat(MAX_CONFIG_BYTES - valid.len()));
        fs::write(&path, &padded).unwrap();
        assert!(dispatch(&check_args(&path)).is_ok());
        fs::write(&path, format!("{padded} ")).unwrap();
        assert_eq!(dispatch(&check_args(&path)).unwrap_err(), INVALID_CONFIG);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn final_component_symlinks_are_rejected_without_echoing_the_target() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let target = fixture.0.join("SYNTHETIC_PRIVATE_TARGET");
        let link = fixture.0.join("link");
        fs::write(&target, AssistantConfig::default().to_json().to_string()).unwrap();
        symlink(&target, &link).unwrap();
        assert_eq!(dispatch(&check_args(&link)).unwrap_err(), INVALID_CONFIG);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn fifo_is_rejected_without_a_writer() {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        let fixture = Fixture::new();
        let path = fixture.0.join("SYNTHETIC_PRIVATE_FIFO");
        let encoded = CString::new(path.as_os_str().as_bytes()).unwrap();
        // SAFETY: encoded owns a NUL-terminated path in this test's private directory.
        assert_eq!(unsafe { libc::mkfifo(encoded.as_ptr(), 0o600) }, 0);
        assert_eq!(dispatch(&check_args(&path)).unwrap_err(), INVALID_CONFIG);
    }
}
