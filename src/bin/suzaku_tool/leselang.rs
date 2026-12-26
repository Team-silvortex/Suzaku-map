//! Explicit, offline Leselang worker entry point. This command owns only a
//! temporary in-memory draft or settings preview.
use std::{
    fs::{self, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

use serde_json::{Value, json};
use suzaku_map::leselang::registry::Target;
use suzaku_map::leselang::{
    self, CompileDiagnostics, MAX_DRAFT_BYTES, MAX_SOURCE_BYTES, MAX_TASK_ARGUMENT_BYTES,
    MAX_TASK_ARGUMENTS, RunOptions, WorkerOptions,
};

const MIN_TIMEOUT_MS: u64 = 100;
const MAX_TIMEOUT_MS: u64 = 10_000;
const CAPABILITIES: [&str; 3] = ["suzaku.read", "suzaku.edit", "suzaku.language"];
const KEYBOARD_CAPABILITIES: [&str; 2] = ["suzaku.read", "suzaku.keyboard"];
const SETTINGS_CAPABILITIES: [&str; 4] = [
    "suzaku.read",
    "suzaku.completion",
    "suzaku.language",
    "suzaku.translation",
];

enum DraftInput {
    Empty,
    Text(String),
    File(PathBuf),
}

enum TaskArgumentInput {
    Text(String),
    File(PathBuf),
}

enum Program {
    File(PathBuf),
    Task(String),
}

enum Command {
    Help,
    Describe(Target),
    Interface(Target),
    Tasks(Target),
    Coverage,
    WorkerCheck {
        worker: PathBuf,
        timeout: Duration,
    },
    Run {
        target: Target,
        source: Program,
        worker: PathBuf,
        language: String,
        draft: DraftInput,
        arguments: Vec<(String, TaskArgumentInput)>,
        grants: Vec<String>,
        timeout: Duration,
        features: WorkerOptions,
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
                "suzaku_tool leselang describe --target settings",
                "suzaku_tool leselang describe --target keyboard",
                "suzaku_tool leselang interface [--target local|native|settings|keyboard]",
                "suzaku_tool leselang tasks [--target local|native|settings|keyboard]",
                "suzaku_tool leselang invoke TASK_ID --worker ABSOLUTE_PATH --allow suzaku.read [--language ID] [--text TEXT | --text-file FILE] [--timeout-ms N]",
                "suzaku_tool leselang invoke TASK_ID --target settings --worker ABSOLUTE_PATH --allow suzaku.read [--timeout-ms N]",
                "suzaku_tool leselang invoke read_settings_revision --target keyboard --worker ABSOLUTE_PATH --allow suzaku.read [--timeout-ms N]",
                "suzaku_tool leselang coverage",
                "suzaku_tool leselang worker-check --worker ABSOLUTE_PATH [--timeout-ms N]",
                "suzaku_tool leselang run FILE --worker ABSOLUTE_PATH [--language ID] [--text TEXT | --text=TEXT | --text-file FILE] [--arg NAME=VALUE | --arg-file NAME=FILE]... [--allow CAPABILITY]... [--timeout-ms N]",
                "suzaku_tool leselang run FILE --target settings --worker ABSOLUTE_PATH [--arg NAME=VALUE | --arg-file NAME=FILE]... [--allow CAPABILITY]... [--timeout-ms N]",
                "suzaku_tool leselang run FILE --target keyboard --worker ABSOLUTE_PATH [--arg NAME=VALUE | --arg-file NAME=FILE]... [--allow CAPABILITY]... [--timeout-ms N]"
            ],
            "default_grants": [],
            "run_options": {
                "--compile-diagnostics": "v1 or v2, content-free compiler error codes",
                "--execution-profile": "v1, optional timing and exchange counters",
                "commands": ["run", "invoke"], "default": "off",
                "policy": "One deadline includes discovery and execution. Unsupported options stop before start."
            },
            "capabilities": CAPABILITIES,
            "settings_capabilities": SETTINGS_CAPABILITIES,
            "keyboard_capabilities": KEYBOARD_CAPABILITIES,
            "timeout_ms": {"default": 5000, "minimum": MIN_TIMEOUT_MS, "maximum": MAX_TIMEOUT_MS},
            "source_limit_bytes": MAX_SOURCE_BYTES,
            "draft_limit_bytes": MAX_DRAFT_BYTES,
            "task_arguments": {"maximum": MAX_TASK_ARGUMENTS, "value_limit_bytes": MAX_TASK_ARGUMENT_BYTES},
            "scope": "Explicit offline worker and isolated in-memory draft or preview. Settings starts in standard mode. Keyboard builds a proposal list. Both start at revision 0. No target connects to desktop input, a phone, model services or personal settings."
        })),
        Command::Describe(target) => Ok(leselang::registry::catalog_for(target)),
        Command::Interface(target) => Ok(leselang::interface::descriptor(target)),
        Command::Tasks(target) => Ok(leselang::interface::catalog(target)),
        Command::Coverage => Ok(leselang::coverage()),
        Command::WorkerCheck { worker, timeout } => leselang::worker_check(&worker, timeout),
        Command::Run {
            target,
            source,
            worker,
            language,
            draft,
            arguments,
            grants,
            timeout,
            features,
        } => {
            let load_draft = || match draft {
                DraftInput::Empty => Ok(String::new()),
                DraftInput::Text(text) => Ok(text),
                DraftInput::File(path) => read_text(&path, MAX_DRAFT_BYTES, "draft"),
            };
            let source = match source {
                Program::Task(id) => {
                    return leselang::interface::invoke(
                        &worker,
                        target,
                        &id,
                        RunOptions {
                            language,
                            draft: load_draft()?,
                            grants,
                            timeout,
                        },
                        features,
                    );
                }
                Program::File(path) => read_text(&path, MAX_SOURCE_BYTES, "source")?,
            };
            let draft = load_draft()?;
            let arguments = arguments
                .into_iter()
                .map(|(name, input)| {
                    let value = match input {
                        TaskArgumentInput::Text(value) => value,
                        TaskArgumentInput::File(path) => {
                            read_text(&path, MAX_TASK_ARGUMENT_BYTES, "argument")?
                        }
                    };
                    Ok((name, value))
                })
                .collect::<Result<Vec<_>, String>>()?;
            if target == Target::Settings {
                return leselang::preview_settings_configured(
                    &worker, &source, &grants, timeout, arguments, features,
                );
            }
            if target == Target::Keyboard {
                return leselang::keyboard::preview(
                    &worker, &source, &grants, timeout, arguments, features,
                );
            }
            leselang::run_configured(
                &worker,
                &source,
                RunOptions {
                    language,
                    draft,
                    grants,
                    timeout,
                },
                arguments,
                features,
            )
        }
    }
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None => return Ok(Command::Help),
        Some("help" | "--help" | "-h") if args.len() == 1 => return Ok(Command::Help),
        Some(command @ ("describe" | "interface" | "tasks")) => {
            let target = match &args[1..] {
                [] => Target::Local,
                [flag, value] if flag == "--target" => match value.as_str() {
                    "local" => Target::Local,
                    "native" => Target::Native,
                    "settings" => Target::Settings,
                    "keyboard" => Target::Keyboard,
                    _ => return Err("Unsupported Lese operation target".into()),
                },
                _ => return Err("Expected only an optional --target".into()),
            };
            return Ok(match command {
                "interface" => Command::Interface(target),
                "tasks" => Command::Tasks(target),
                _ => Command::Describe(target),
            });
        }
        Some("coverage") if args.len() == 1 => return Ok(Command::Coverage),
        Some("worker-check") => return parse_worker_check(&args[1..]),
        Some("run" | "invoke") => {}
        _ => {
            return Err(
                "Expected leselang describe, interface, tasks, coverage, worker-check, run or invoke. See leselang --help"
                    .into(),
            );
        }
    }
    let source = args
        .get(1)
        .filter(|value| !value.is_empty() && !value.starts_with("--"))
        .ok_or("Expected a source file for run or a task ID for invoke")?;
    let invoke = args[0] == "invoke";
    let mut worker = None;
    let mut target = None;
    let mut language = None;
    let mut draft = None;
    let mut timeout = None;
    let mut features = WorkerOptions::default();
    let mut arguments: Vec<(String, TaskArgumentInput)> = Vec::new();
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
            "--compile-diagnostics" if features.compile_diagnostics.is_none() => {
                features.compile_diagnostics = Some(match value {
                    "v1" => CompileDiagnostics::V1,
                    "v2" => CompileDiagnostics::V2,
                    _ => return Err("Unsupported compile diagnostics version".into()),
                });
            }
            "--execution-profile" if !features.execution_profile && value == "v1" => {
                features.execution_profile = true;
            }
            "--target" if target.is_none() => {
                target = Some(match value {
                    "local" => Target::Local,
                    "settings" => Target::Settings,
                    "keyboard" => Target::Keyboard,
                    _ => return Err("Unsupported Lese execution target".into()),
                });
            }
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
            "--arg" | "--arg-file" if !invoke => {
                let (name, value) = value
                    .split_once('=')
                    .ok_or("Task arguments require NAME=VALUE or NAME=FILE")?;
                if arguments.len() >= MAX_TASK_ARGUMENTS {
                    return Err("Too many task arguments".into());
                }
                if arguments.iter().any(|(previous, _)| previous == name) {
                    return Err("Duplicate task argument name".into());
                }
                let input = if option == "--arg" {
                    if value.len() > MAX_TASK_ARGUMENT_BYTES {
                        return Err("Task argument exceeds the byte limit".into());
                    }
                    TaskArgumentInput::Text(value.to_owned())
                } else {
                    if value.is_empty() {
                        return Err("--arg-file requires an explicit file".into());
                    }
                    TaskArgumentInput::File(PathBuf::from(value))
                };
                arguments.push((name.to_owned(), input));
            }
            "--allow" => {
                if !CAPABILITIES.contains(&value)
                    && !SETTINGS_CAPABILITIES.contains(&value)
                    && !KEYBOARD_CAPABILITIES.contains(&value)
                {
                    return Err("Unsupported capability; see leselang --help".into());
                }
                if grants.iter().any(|grant| grant == value) {
                    return Err("Duplicate capability grant".into());
                }
                grants.push(value.to_owned());
            }
            "--timeout-ms" if timeout.is_none() => {
                timeout = Some(parse_timeout(value)?);
            }
            _ => return Err("Unknown or repeated option; see leselang --help".into()),
        }
        remaining = rest;
    }
    let target = target.unwrap_or(Target::Local);
    let allowed: &[&str] = match target {
        Target::Settings | Target::Keyboard => {
            if draft.is_some() || language.is_some() {
                return Err("Settings preview does not accept draft or language options".into());
            }
            if target == Target::Keyboard {
                &KEYBOARD_CAPABILITIES
            } else {
                &SETTINGS_CAPABILITIES
            }
        }
        Target::Local => &CAPABILITIES,
        Target::Native => return Err("Unsupported Lese execution target".into()),
    };
    if grants
        .iter()
        .any(|grant| !allowed.contains(&grant.as_str()))
    {
        return Err("Unsupported capability; see leselang --help".into());
    }
    let defaults = RunOptions::default();
    Ok(Command::Run {
        target,
        source: if invoke {
            leselang::interface::validate_invocation(target, source, &grants)?;
            Program::Task(source.clone())
        } else {
            Program::File(PathBuf::from(source))
        },
        worker: worker.ok_or("An explicit --worker ABSOLUTE_PATH is required")?,
        language: language.unwrap_or(defaults.language),
        draft: draft.unwrap_or(DraftInput::Empty),
        arguments,
        grants,
        timeout: timeout.unwrap_or(defaults.timeout),
        features,
    })
}

fn parse_worker_check(mut args: &[String]) -> Result<Command, String> {
    let mut worker = None;
    let mut timeout = None;
    while !args.is_empty() {
        let [option, value, rest @ ..] = args else {
            return Err("Missing option value; see leselang --help".into());
        };
        if value.starts_with("--") {
            return Err("Missing option value; see leselang --help".into());
        }
        match option.as_str() {
            "--worker" if worker.is_none() => {
                let path = PathBuf::from(value);
                if !path.is_absolute() {
                    return Err("--worker requires an absolute executable path".into());
                }
                worker = Some(path);
            }
            "--timeout-ms" if timeout.is_none() => timeout = Some(parse_timeout(value)?),
            _ => return Err("Unknown or repeated option; see leselang --help".into()),
        }
        args = rest;
    }
    Ok(Command::WorkerCheck {
        worker: worker
            .ok_or("worker-check requires --worker ABSOLUTE_PATH; no worker is auto-discovered")?,
        timeout: timeout.unwrap_or(RunOptions::default().timeout),
    })
}

fn parse_timeout(value: &str) -> Result<Duration, String> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("--timeout-ms requires an integer from 100 to 10000".into());
    }
    value
        .parse::<u64>()
        .ok()
        .filter(|value| (MIN_TIMEOUT_MS..=MAX_TIMEOUT_MS).contains(value))
        .map(Duration::from_millis)
        .ok_or_else(|| "--timeout-ms requires an integer from 100 to 10000".into())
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
        assert_eq!(coverage["operations"].as_array().unwrap().len(), 43);
        assert_eq!(coverage["keyboard_execution"], "isolated_keyboard_preview");
        assert_eq!(
            coverage["keyboard_settings"]["suzaku.keyboard.day_night"]["command_arguments"],
            serde_json::json!(["light", "dark"])
        );
        assert_eq!(
            coverage["android_keyboard_proposals"]["operation_count"],
            13
        );
        assert_eq!(
            coverage["android_keyboard_proposals"]["device_attached"],
            false
        );
        assert_eq!(
            coverage["android_keyboard_proposals"]["review_required"],
            true
        );
        assert_eq!(coverage["settings_execution"], "isolated_settings_preview");
        assert_eq!(coverage["local_execution"], "isolated_local");
        assert_eq!(coverage["assistant_ui"], cfg!(feature = "gpu"));
        assert_eq!(
            coverage["native_assistant_attachment"],
            cfg!(all(target_os = "linux", feature = "gpu"))
        );
        assert_eq!(coverage["assistant_model"], true);
        assert_eq!(coverage["assistant_proposals"]["operation_count"], 33);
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
        assert_eq!(native["operations"].as_array().unwrap().len(), 29);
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
    fn settings_preview_requires_its_own_target_and_excludes_draft_options() {
        let base = ["run", "x", "--worker", worker_path()];
        assert!(matches!(
            parsed(
                &[
                    &base[..],
                    &["--allow", "suzaku.completion", "--target", "settings"]
                ]
                .concat()
            ),
            Command::Run {
                target: Target::Settings,
                ..
            }
        ));
        for extras in [
            vec!["--allow", "suzaku.completion"],
            vec!["--target", "local", "--allow", "suzaku.completion"],
            vec!["--allow", "suzaku.edit", "--target", "settings"],
            vec!["--target", "local", "--allow", "suzaku.translation"],
            vec!["--target", "settings", "--text="],
            vec!["--text-file", "unused", "--target", "settings"],
            vec!["--target", "settings", "--language", "en"],
            vec!["--target", "settings", "--target", "local"],
        ] {
            assert!(parse_args(&args(&[&base[..], extras.as_slice()].concat())).is_err());
        }
        for grant in SETTINGS_CAPABILITIES {
            assert!(matches!(
                parsed(&[&base[..], &["--target", "settings", "--allow", grant]].concat()),
                Command::Run {
                    target: Target::Settings,
                    ..
                }
            ));
        }
        let catalog = dispatch(&args(&["describe", "--target", "settings"])).unwrap();
        assert_eq!(catalog["operations"].as_array().unwrap().len(), 5);
    }

    #[test]
    fn run_defaults_require_an_explicit_absolute_worker_and_no_grants() {
        let Command::Run {
            target,
            source,
            worker,
            language,
            draft,
            arguments,
            grants,
            timeout,
            features,
        } = parsed(&["run", "example.lese", "--worker", worker_path()])
        else {
            panic!("expected run command");
        };
        assert!(matches!(source, Program::File(path) if path == Path::new("example.lese")));
        assert_eq!(target, Target::Local);
        assert_eq!(worker, Path::new(worker_path()));
        assert_eq!(language, "en");
        assert!(matches!(draft, DraftInput::Empty));
        assert!(arguments.is_empty());
        assert!(grants.is_empty());
        assert_eq!(features, WorkerOptions::default());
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
    fn fixed_task_rejection_precedes_draft_file_access() {
        for (name, grant, expected) in [
            ("read_draft", "suzaku.edit", "task_requires_read_only_grant"),
            ("private.lese", "suzaku.read", "unknown_task"),
            ("read_completion_mode", "suzaku.read", "unknown_task"),
        ] {
            let values = args(&[
                "invoke",
                name,
                "--worker",
                worker_path(),
                "--allow",
                grant,
                "--text-file",
                "missing-test-input.txt",
            ]);
            assert_eq!(dispatch(&values).unwrap_err(), expected);
        }
        for command in ["interface", "tasks"] {
            for extra in [
                "--text",
                "--arg",
                "--worker",
                "--allow",
                "--execution-profile",
            ] {
                assert!(parse_args(&args(&[command, extra, "unused"])).is_err());
            }
        }
    }

    #[test]
    fn worker_extensions_are_explicit_versioned_and_only_for_runs() {
        let base = ["run", "task.lese", "--worker", worker_path()];
        let flags = ["--compile-diagnostics", "v2", "--execution-profile", "v1"];
        let Command::Run { features, .. } = parsed(&[&base[..], &flags].concat()) else {
            panic!("expected a run");
        };
        assert_eq!(features.compile_diagnostics, Some(CompileDiagnostics::V2));
        assert!(features.execution_profile);
        for extra in [
            vec!["--execution-profile", "v2"],
            vec!["--compile-diagnostics", "V2"],
            vec!["--compile-diagnostics", "v1", "--compile-diagnostics", "v2"],
            vec!["--execution-profile", "v1", "--execution-profile", "v1"],
        ] {
            assert!(parse_args(&args(&[&base[..], &extra].concat())).is_err());
        }
        for option in flags.chunks_exact(2) {
            let check = ["worker-check", "--worker", worker_path()];
            assert!(parse_args(&args(&[&check[..], option].concat())).is_err());
        }
    }

    #[test]
    fn worker_check_accepts_only_explicit_worker_and_bounded_timeout() {
        for value in ["100", "5000", "10000"] {
            let Command::WorkerCheck { worker, timeout } = parsed(&[
                "worker-check",
                "--worker",
                worker_path(),
                "--timeout-ms",
                value,
            ]) else {
                panic!("expected worker-check");
            };
            assert_eq!(worker, Path::new(worker_path()));
            assert_eq!(timeout, Duration::from_millis(value.parse().unwrap()));
        }
        assert!(
            matches!(parsed(&["worker-check", "--worker", worker_path()]),
            Command::WorkerCheck { timeout, .. } if timeout == Duration::from_secs(5))
        );
        for values in [
            vec!["worker-check"],
            vec!["worker-check", "--worker", "relative"],
            vec!["worker-check", "--worker", ""],
            vec!["worker-check", "--worker"],
            vec!["worker-check", "--worker", "--timeout-ms", "100"],
        ] {
            assert!(parse_args(&args(&values)).is_err());
        }
    }

    #[test]
    fn worker_check_cannot_send_user_data_or_execution_authority() {
        let private = "synthetic-private-data";
        for suffix in [
            vec!["--text", private],
            vec!["--text=synthetic-private-data"],
            vec!["--text-file", private],
            vec!["--arg", private],
            vec!["--arg-file", private],
            vec!["--allow", "suzaku.read"],
            vec!["--language", "en"],
            vec!["--target", "native"],
            vec!["--worker", worker_path()],
            vec![private],
            vec!["--timeout-ms", "99"],
            vec!["--timeout-ms", "10001"],
            vec!["--timeout-ms", "+100"],
            vec!["--timeout-ms", "100.0"],
            vec!["--timeout-ms", "100", "--timeout-ms", "100"],
        ] {
            let input = [
                ["worker-check", "--worker", worker_path()].as_slice(),
                suffix.as_slice(),
            ]
            .concat();
            let error = parse_args(&args(&input)).err().expect("must reject");
            assert!(!error.contains(private));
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
    fn named_task_arguments_accept_literal_data_and_mixed_file_sources() {
        for literal in ["", "lo", "a=b=c", "  こんにちは  ", "--allow=suzaku.edit"] {
            let argument = format!("fragment={literal}");
            assert!(
                parse_args(&args(&[
                    "run",
                    "example.lese",
                    "--worker",
                    worker_path(),
                    "--arg",
                    &argument,
                ]))
                .is_ok(),
                "named literal argument was rejected"
            );
        }
        // Parsing must preserve source selection without opening either file.
        assert!(
            parse_args(&args(&[
                "run",
                "example.lese",
                "--arg",
                "fragment=lo",
                "--arg-file",
                "message=synthetic-missing-input.txt",
                "--arg",
                "empty=",
                "--arg-file",
                "other=path=with=equals.txt",
                "--worker",
                worker_path(),
            ]))
            .is_ok()
        );
    }

    #[test]
    fn named_task_arguments_count_all_sources_toward_the_eight_input_limit() {
        let mut values = args(&["run", "example.lese", "--worker", worker_path()]);
        for index in 0..8 {
            values.push(
                if index % 2 == 0 {
                    "--arg"
                } else {
                    "--arg-file"
                }
                .into(),
            );
            values.push(format!("input{index}=synthetic-value"));
        }
        assert!(parse_args(&values).is_ok(), "eight task arguments must fit");
        values.extend(args(&["--arg", "ninth=value"]));
        assert!(
            parse_args(&values).is_err(),
            "a ninth task argument must fail"
        );
    }

    #[test]
    fn named_literal_argument_limit_counts_utf8_bytes_not_characters() {
        let exact = "界".repeat(4096 / 3) + "a";
        for (value, accepted) in [(exact.clone(), true), (format!("{exact}a"), false)] {
            let argument = format!("fragment={value}");
            assert_eq!(
                parse_args(&args(&[
                    "run",
                    "example.lese",
                    "--worker",
                    worker_path(),
                    "--arg",
                    &argument,
                ]))
                .is_ok(),
                accepted
            );
        }
    }

    #[test]
    fn duplicate_and_malformed_named_inputs_are_rejected_without_echo() {
        let marker = "SYNTHETIC_PRIVATE_ARGUMENT";
        let literal = format!("fragment={marker}");
        let file = format!("fragment={marker}.txt");
        for suffix in [
            vec!["--arg", literal.as_str(), "--arg", "fragment=other"],
            vec!["--arg", literal.as_str(), "--arg-file", file.as_str()],
            vec!["--arg-file", file.as_str(), "--arg", literal.as_str()],
            vec![
                "--arg-file",
                file.as_str(),
                "--arg-file",
                "fragment=other.txt",
            ],
            vec!["--arg", marker],
            vec!["--arg-file", marker],
            vec!["--arg-file", "fragment="],
            vec!["--arg"],
            vec!["--arg-file"],
            vec!["--arg", "--allow", "suzaku.edit"],
        ] {
            let values = [
                ["run", "example.lese", "--worker", worker_path()].as_slice(),
                suffix.as_slice(),
            ]
            .concat();
            let error = parse_args(&args(&values))
                .err()
                .expect("invalid named input");
            assert!(!error.contains(marker));
            assert!(!error.contains("example.lese"));
        }
    }

    #[test]
    fn named_argument_files_are_bounded_regular_utf8_files_before_worker_start() {
        let fixture = Fixture::new();
        let source = fixture.0.join("program.lese");
        fs::write(&source, "fn main(fragment: string) = fragment").unwrap();
        let path = fixture.0.join("SYNTHETIC_PRIVATE_ARGUMENT.txt");
        let source = source.to_str().unwrap();
        let argument = format!("fragment={}", path.display());
        let values = args(&[
            "run",
            source,
            "--worker",
            worker_path(),
            "--arg-file",
            &argument,
        ]);
        for contents in [vec![b'x'; 4097], vec![0xf0, 0x28, 0x8c, 0x28]] {
            fs::write(&path, contents).unwrap();
            let error = dispatch(&values).unwrap_err();
            assert_eq!(
                error,
                "argument must be a readable regular non-symlink UTF-8 file within its byte limit"
            );
            assert!(!error.contains("SYNTHETIC_PRIVATE_ARGUMENT"));
            assert!(!error.contains(source));
        }
        let directory_argument = format!("fragment={}", fixture.0.display());
        let error = dispatch(&args(&[
            "run",
            source,
            "--worker",
            worker_path(),
            "--arg-file",
            &directory_argument,
        ]))
        .unwrap_err();
        assert_eq!(
            error,
            "argument must be a readable regular non-symlink UTF-8 file within its byte limit"
        );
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
