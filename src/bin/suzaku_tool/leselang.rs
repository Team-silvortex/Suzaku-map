//! Explicit, offline Leselang worker entry point. This command owns only a
//! temporary in-memory draft, never the running desktop input method.
use std::{
    fs::{self, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

use serde_json::{Value, json};
use suzaku_map::leselang::registry::Target;
use suzaku_map::leselang::{self, MAX_DRAFT_BYTES, MAX_SOURCE_BYTES, RunOptions};

const MIN_TIMEOUT_MS: u64 = 100;
const MAX_TIMEOUT_MS: u64 = 10_000;
const CAPABILITIES: [&str; 3] = ["suzaku.read", "suzaku.edit", "suzaku.language"];

enum DraftInput {
    Empty,
    Text(String),
    File(PathBuf),
}

enum Command {
    Help,
    Describe(Target),
    Coverage,
    Run {
        source: PathBuf,
        worker: PathBuf,
        language: String,
        draft: DraftInput,
        grants: Vec<String>,
        timeout: Duration,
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
                "suzaku_tool leselang describe",
                "suzaku_tool leselang describe --target native (owner-bridge declarations only)",
                "suzaku_tool leselang coverage",
                "suzaku_tool leselang run FILE --worker ABSOLUTE_PATH [--language ID] [--text TEXT | --text=TEXT | --text-file FILE] [--allow CAPABILITY]... [--timeout-ms N]"
            ],
            "default_grants": [],
            "capabilities": CAPABILITIES,
            "timeout_ms": {"default": 5000, "minimum": MIN_TIMEOUT_MS, "maximum": MAX_TIMEOUT_MS},
            "source_limit_bytes": MAX_SOURCE_BYTES,
            "draft_limit_bytes": MAX_DRAFT_BYTES,
            "scope": "Explicit offline worker and isolated in-memory draft; no desktop input, model service, personal settings or automatic downloads."
        })),
        Command::Describe(target) => Ok(leselang::registry::catalog_for(target)),
        Command::Coverage => Ok(leselang::coverage()),
        Command::Run {
            source,
            worker,
            language,
            draft,
            grants,
            timeout,
        } => {
            let source = read_text(&source, MAX_SOURCE_BYTES, "source")?;
            let draft = match draft {
                DraftInput::Empty => String::new(),
                DraftInput::Text(text) => text,
                DraftInput::File(path) => read_text(&path, MAX_DRAFT_BYTES, "draft")?,
            };
            leselang::run(
                &worker,
                &source,
                RunOptions {
                    language,
                    draft,
                    grants,
                    timeout,
                },
            )
        }
    }
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None => return Ok(Command::Help),
        Some("help" | "--help" | "-h") if args.len() == 1 => return Ok(Command::Help),
        Some("describe") if args.len() == 1 => return Ok(Command::Describe(Target::Local)),
        Some("describe") if args.len() == 3 && args[1] == "--target" => {
            return match args[2].as_str() {
                "local" => Ok(Command::Describe(Target::Local)),
                "native" => Ok(Command::Describe(Target::Native)),
                _ => Err("Unsupported Lese operation target".into()),
            };
        }
        Some("coverage") if args.len() == 1 => return Ok(Command::Coverage),
        Some("run") => {}
        _ => return Err("Expected leselang describe or run; see leselang --help".into()),
    }
    let source = args
        .get(1)
        .filter(|value| !value.is_empty() && !value.starts_with("--"))
        .ok_or("run requires an explicit source file")?;
    let mut worker = None;
    let mut language = None;
    let mut draft = None;
    let mut timeout = None;
    let mut grants: Vec<String> = Vec::new();
    let mut remaining = &args[2..];
    while !remaining.is_empty() {
        // The attached form unambiguously treats option-shaped text as data,
        // while the separated form still catches accidentally omitted values.
        let (option, value, rest) = if let Some(text) = remaining[0].strip_prefix("--text=") {
            ("--text", text, &remaining[1..])
        } else {
            let [option, value, rest @ ..] = remaining else {
                return Err("Missing option value; see leselang --help".into());
            };
            if value.starts_with("--") {
                return Err("Missing option value; see leselang --help".into());
            }
            (option.as_str(), value.as_str(), rest)
        };
        match option {
            "--worker" if worker.is_none() => {
                let path = PathBuf::from(value);
                if !path.is_absolute() {
                    return Err("--worker requires an absolute executable path".into());
                }
                worker = Some(path);
            }
            "--language" if language.is_none() => {
                if value.is_empty() {
                    return Err("--language requires a supported language ID".into());
                }
                language = Some(value.to_owned());
            }
            "--text" if draft.is_none() => {
                if value.len() > MAX_DRAFT_BYTES {
                    return Err("Draft exceeds the byte limit".into());
                }
                draft = Some(DraftInput::Text(value.to_owned()));
            }
            "--text-file" if draft.is_none() => {
                if value.is_empty() {
                    return Err("--text-file requires an explicit file".into());
                }
                draft = Some(DraftInput::File(PathBuf::from(value)));
            }
            "--allow" => {
                if !CAPABILITIES.contains(&value) {
                    return Err("Unsupported capability; see leselang --help".into());
                }
                if grants.iter().any(|grant| grant == value) {
                    return Err("Duplicate capability grant".into());
                }
                grants.push(value.to_owned());
            }
            "--timeout-ms" if timeout.is_none() => {
                if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err("--timeout-ms requires an integer from 100 to 10000".into());
                }
                let milliseconds = value
                    .parse::<u64>()
                    .ok()
                    .filter(|value| (MIN_TIMEOUT_MS..=MAX_TIMEOUT_MS).contains(value))
                    .ok_or("--timeout-ms requires an integer from 100 to 10000")?;
                timeout = Some(Duration::from_millis(milliseconds));
            }
            _ => return Err("Unknown or repeated option; see leselang --help".into()),
        }
        remaining = rest;
    }
    let defaults = RunOptions::default();
    Ok(Command::Run {
        source: PathBuf::from(source),
        worker: worker
            .ok_or("run requires --worker ABSOLUTE_PATH; no worker is auto-discovered")?,
        language: language.unwrap_or(defaults.language),
        draft: draft.unwrap_or(DraftInput::Empty),
        grants,
        timeout: timeout.unwrap_or(defaults.timeout),
    })
}

fn read_text(path: &Path, limit: usize, kind: &str) -> Result<String, String> {
    let invalid = || {
        format!("{kind} must be a readable regular non-symlink UTF-8 file within its byte limit")
    };
    let metadata = fs::symlink_metadata(path).map_err(|_| invalid())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > limit as u64 {
        return Err(invalid());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Reject final-component swaps to symlinks and never block opening a FIFO.
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(|_| invalid())?;
    let opened = file.metadata().map_err(|_| invalid())?;
    if !opened.is_file() || opened.len() > limit as u64 {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| invalid())?;
    if bytes.len() > limit {
        return Err(invalid());
    }
    String::from_utf8(bytes).map_err(|_| invalid())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn parsed(values: &[&str]) -> Command {
        parse_args(&args(values)).unwrap_or_else(|error| panic!("unexpected parser error: {error}"))
    }

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            for _ in 0..100 {
                let path = std::env::temp_dir().join(format!(
                    "suzaku-leselang-cli-{}-{}",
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
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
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

    fn worker_path() -> &'static str {
        #[cfg(windows)]
        {
            "C:\\leselang-test\\worker.exe"
        }
        #[cfg(not(windows))]
        {
            "/leselang-test/worker"
        }
    }

    #[test]
    fn help_and_describe_do_not_require_a_worker_or_read_files() {
        assert!(matches!(parsed(&[]), Command::Help));
        assert!(matches!(parsed(&["--help"]), Command::Help));
        assert!(matches!(
            parsed(&["describe"]),
            Command::Describe(Target::Local)
        ));
        assert!(dispatch(&args(&["describe"])).is_ok());
        for values in [vec!["describe", "extra"], vec!["--help", "extra"]] {
            assert!(parse_args(&args(&values)).is_err());
        }
    }

    #[test]
    fn coverage_and_native_discovery_are_metadata_not_a_live_execution_target() {
        assert!(matches!(parsed(&["coverage"]), Command::Coverage));
        assert!(matches!(
            parsed(&["describe", "--target", "native"]),
            Command::Describe(Target::Native)
        ));
        let coverage = dispatch(&args(&["coverage"])).unwrap();
        assert_eq!(coverage["operations"].as_array().unwrap().len(), 21);
        assert_eq!(coverage["local_execution"], "isolated_local");
        assert_eq!(coverage["assistant_ui"], cfg!(feature = "gpu"));
        assert_eq!(
            coverage["native_assistant_attachment"],
            cfg!(all(target_os = "linux", feature = "gpu"))
        );
        assert_eq!(coverage["assistant_model"], false);
        assert_eq!(coverage["native_cli_scripts"], false);
        assert_eq!(coverage["native_queue"], cfg!(target_os = "linux"));
        assert_eq!(coverage["native_default_attachment"], false);
        assert_eq!(
            coverage["native_execution"],
            if cfg!(target_os = "linux") {
                "explicit_owner_queue; no CLI attachment"
            } else {
                "owner_bridge_only; no native transport"
            }
        );
        let native = dispatch(&args(&["describe", "--target", "native"])).unwrap();
        assert_eq!(native["operations"].as_array().unwrap().len(), 18);
        assert!(
            !native["operations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|operation| operation["name"] == "suzaku.language.set")
        );
        for values in [
            vec!["describe", "--target", "desktop"],
            vec!["coverage", "--target", "native"],
            vec!["run-native"],
            vec!["run", "x", "--worker", worker_path(), "--target", "native"],
        ] {
            assert!(parse_args(&args(&values)).is_err());
        }
    }

    #[test]
    fn run_defaults_require_an_explicit_absolute_worker_and_no_grants() {
        let Command::Run {
            source,
            worker,
            language,
            draft,
            grants,
            timeout,
        } = parsed(&["run", "example.lese", "--worker", worker_path()])
        else {
            panic!("expected run command");
        };
        assert_eq!(source, Path::new("example.lese"));
        assert_eq!(worker, Path::new(worker_path()));
        assert_eq!(language, "en");
        assert!(matches!(draft, DraftInput::Empty));
        assert!(grants.is_empty());
        assert_eq!(timeout, Duration::from_secs(5));
        for values in [
            vec!["run"],
            vec!["run", "example.lese"],
            vec!["run", "--worker", worker_path()],
            vec!["run", "example.lese", "--worker", "relative-worker"],
            vec!["run", "example.lese", "--worker", ""],
        ] {
            assert!(parse_args(&args(&values)).is_err());
        }
    }

    #[test]
    fn valid_options_preserve_explicit_text_and_independent_grants() {
        let Command::Run {
            language,
            draft,
            grants,
            timeout,
            ..
        } = parsed(&[
            "run",
            "example.lese",
            "--text",
            "  こんにちは  ",
            "--allow",
            "suzaku.read",
            "--allow",
            "suzaku.edit",
            "--allow",
            "suzaku.language",
            "--language",
            "ja",
            "--timeout-ms",
            "10000",
            "--worker",
            worker_path(),
        ])
        else {
            panic!("expected run command");
        };
        assert_eq!(language, "ja");
        assert!(matches!(draft, DraftInput::Text(text) if text == "  こんにちは  "));
        assert_eq!(grants, CAPABILITIES);
        assert_eq!(timeout, Duration::from_secs(10));
        assert!(matches!(
            parsed(&["run", "f", "--worker", worker_path(), "--text", ""]),
            Command::Run { draft: DraftInput::Text(text), .. } if text.is_empty()
        ));
        assert!(matches!(
            parsed(&["run", "f", "--worker", worker_path(), "--text-file", "draft.txt"]),
            Command::Run { draft: DraftInput::File(path), .. } if path == Path::new("draft.txt")
        ));
    }

    #[test]
    fn duplicate_unknown_missing_and_conflicting_options_are_rejected_without_echo() {
        let secret = "sensitive-draft-not-for-errors";
        let base = ["run", "example.lese", "--worker", worker_path()];
        for suffix in [
            vec!["--worker", worker_path()],
            vec!["--language", "en", "--language", "ja"],
            vec!["--text", secret, "--text", "other"],
            vec!["--text", secret, "--text-file", "draft.txt"],
            vec!["--text-file", "draft.txt", "--text", secret],
            vec!["--text-file", "draft.txt", "--text-file", "other.txt"],
            vec!["--timeout-ms", "100", "--timeout-ms", "200"],
            vec!["--allow", "suzaku.read", "--allow", "suzaku.read"],
            vec!["--allow", secret],
            vec!["--unknown", secret],
            vec!["--language", ""],
            vec!["--text-file", ""],
            vec!["--text"],
            vec!["--text", "--allow", "suzaku.read"],
            vec![secret],
        ] {
            let values = [base.as_slice(), suffix.as_slice()].concat();
            let error = parse_args(&args(&values)).err().expect("invalid arguments");
            assert!(!error.contains(secret));
            assert!(!error.contains("example.lese"));
            assert!(!error.contains("draft.txt"));
        }
    }

    #[test]
    fn timeout_accepts_only_bounded_unsigned_decimal_milliseconds() {
        for value in ["100", "101", "5000", "10000"] {
            assert!(
                parse_args(&args(&[
                    "run",
                    "f",
                    "--worker",
                    worker_path(),
                    "--timeout-ms",
                    value,
                ]))
                .is_ok()
            );
        }
        for value in [
            "",
            "0",
            "99",
            "10001",
            "-100",
            "+100",
            "100.0",
            "1e3",
            " 100",
            "100 ",
            "18446744073709551616",
            "１００",
        ] {
            assert!(
                parse_args(&args(&[
                    "run",
                    "f",
                    "--worker",
                    worker_path(),
                    "--timeout-ms",
                    value,
                ]))
                .is_err()
            );
        }
    }

    #[test]
    fn literal_draft_limit_counts_utf8_bytes_not_characters() {
        let exact = "界".repeat(MAX_DRAFT_BYTES / 3) + &"a".repeat(MAX_DRAFT_BYTES % 3);
        let larger = format!("{exact}a");
        for (text, expected) in [(exact.as_str(), true), (larger.as_str(), false)] {
            assert_eq!(
                parse_args(&args(&[
                    "run",
                    "f",
                    "--worker",
                    worker_path(),
                    "--text",
                    text,
                ]))
                .is_ok(),
                expected
            );
        }
    }

    #[test]
    fn attached_text_accepts_option_shaped_literals_and_empty_drafts() {
        for literal in ["--help", "--foo bar", "--allow=suzaku.edit", "a=b", ""] {
            let attached = format!("--text={literal}");
            for values in [
                vec!["run", "f", "--worker", worker_path(), attached.as_str()],
                vec!["run", "f", attached.as_str(), "--worker", worker_path()],
            ] {
                assert!(matches!(
                    parsed(&values),
                    Command::Run { draft: DraftInput::Text(text), grants, .. }
                        if text == literal && grants.is_empty()
                ));
            }
        }
    }

    #[test]
    fn attached_text_obeys_existing_byte_limits_and_exclusivity() {
        let exact = "界".repeat(MAX_DRAFT_BYTES / 3) + &"a".repeat(MAX_DRAFT_BYTES % 3);
        for (literal, accepted) in [(exact.clone(), true), (format!("{exact}a"), false)] {
            let attached = format!("--text={literal}");
            assert_eq!(
                parse_args(&args(&["run", "f", "--worker", worker_path(), &attached])).is_ok(),
                accepted
            );
        }
        for suffix in [
            vec!["--text=x", "--text=y"],
            vec!["--text=x", "--text", "y"],
            vec!["--text", "x", "--text=y"],
            vec!["--text=x", "--text-file", "draft.txt"],
            vec!["--text-file", "draft.txt", "--text=x"],
            vec!["--text=", "--text=y"],
        ] {
            let values = [
                ["run", "f", "--worker", worker_path()].as_slice(),
                suffix.as_slice(),
            ]
            .concat();
            assert!(parse_args(&args(&values)).is_err());
        }
    }

    #[test]
    fn file_reads_enforce_exact_byte_limits_and_utf8() {
        let fixture = Fixture::new();
        let path = fixture.0.join("input");
        for limit in [MAX_SOURCE_BYTES, MAX_DRAFT_BYTES] {
            for length in [0, limit - 1, limit, limit + 1] {
                fs::write(&path, "x".repeat(length)).unwrap();
                assert_eq!(read_text(&path, limit, "source").is_ok(), length <= limit);
            }
            fs::write(&path, [0xf0, 0x28, 0x8c, 0x28]).unwrap();
            assert!(read_text(&path, limit, "source").is_err());
            fs::write(&path, "日本語😀").unwrap();
            assert_eq!(read_text(&path, limit, "source").unwrap(), "日本語😀");
        }
    }

    #[test]
    fn missing_and_non_regular_files_fail_without_paths_or_contents() {
        let fixture = Fixture::new();
        let missing = fixture.0.join("sensitive-path-not-for-errors");
        for path in [&missing, &fixture.0] {
            let error = read_text(path, MAX_SOURCE_BYTES, "source").unwrap_err();
            assert!(!error.contains("sensitive-path-not-for-errors"));
            assert!(!error.contains(&fixture.0.display().to_string()));
        }
    }

    #[cfg(unix)]
    #[test]
    fn final_component_symlinks_are_rejected() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let target = fixture.0.join("target");
        let link = fixture.0.join("link");
        fs::write(&target, "sensitive-source").unwrap();
        symlink(&target, &link).unwrap();
        let error = read_text(&link, MAX_SOURCE_BYTES, "source").unwrap_err();
        assert!(!error.contains("sensitive-source"));
        assert!(!error.contains(&target.display().to_string()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn fifo_is_rejected_without_waiting_for_a_writer() {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        let fixture = Fixture::new();
        let path = fixture.0.join("fifo");
        let encoded = CString::new(path.as_os_str().as_bytes()).unwrap();
        // SAFETY: encoded is a NUL-terminated owned path in this test's private directory.
        assert_eq!(unsafe { libc::mkfifo(encoded.as_ptr(), 0o600) }, 0);
        assert!(read_text(&path, MAX_SOURCE_BYTES, "source").is_err());
    }
}
