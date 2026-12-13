//! Fresh-process local input measurements. No desktop, user settings or models.
//! Run once per language with `builtin`, `packs`, `disabled`, `history`, `soak`,
//! `mixed` (empty preferences) or `learned` (one confirmed local choice).
use std::{fs, hint::black_box, path::Path, time::Instant};
use suzaku_map::{
    ime::{
        CommitOptions, EngineConfig, InputSource, XRTabletImeEngine, candidate_mix::CandidateKind,
    },
    ime_host::HostImeSession,
    lexicon::packs::{self, PackStore},
};

fn anonymous_kib() -> Option<u64> {
    fs::read_to_string("/proc/self/smaps_rollup")
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("Anonymous:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

// Construct the raw registry before timing. Calling recommended() or install()
// here would validate the vocabulary and warm the process under measurement.
fn registry(language: &str, enabled: bool) -> (String, usize) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/offline-packs");
    let prefix = format!("{language}-");
    let mut paths: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "json")
                && path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(&prefix)
        })
        .collect();
    paths.sort();
    assert_eq!(paths.len(), if language == "ja" { 9 } else { 8 });
    let mut raw = String::from(r#"{"format_version":1,"packages":["#);
    for (i, path) in paths.iter().enumerate() {
        if i != 0 {
            raw.push(',');
        }
        raw.push_str(if enabled {
            r#"{"enabled":true,"package":"#
        } else {
            r#"{"enabled":false,"package":"#
        });
        raw.push_str(&fs::read_to_string(path).unwrap());
        raw.push('}');
    }
    raw.push_str("]}");
    (raw, paths.len())
}

fn startup(config: EngineConfig, seed: &str, mode: &str) {
    let directory = std::env::temp_dir().join(format!("suzaku-startup-{}", std::process::id()));
    let store = PackStore::new(directory.clone()).unwrap();
    fs::create_dir(&directory).unwrap();
    let count = if mode == "builtin" {
        0
    } else {
        let (raw, count) = registry(&config.default_language, mode == "packs");
        fs::write(store.path(), raw).unwrap();
        count
    };
    let start = Instant::now();
    let report = packs::initialize(&store).unwrap();
    let load = start.elapsed();
    assert!(report.errors.is_empty(), "{report:?}");
    assert_eq!(report.loaded.len(), if mode == "packs" { count } else { 0 });
    assert_eq!(
        report.disabled.len(),
        if mode == "disabled" { count } else { 0 }
    );
    let mut engine = XRTabletImeEngine::new(config);
    engine.enable_ibus_candidate_mix();
    let frame = engine.seed(seed);
    let first = start.elapsed();
    assert_eq!(frame.seed_text, seed);
    assert!(!frame.candidate_labels.is_empty());
    println!(
        "{}",
        serde_json::json!({
            "load_us": load.as_nanos() as f64 / 1000.,
            "first_us": first.as_nanos() as f64 / 1000.,
            "anonymous_kib": anonymous_kib()
        })
    );
    if count > 0 {
        fs::remove_file(store.path()).unwrap();
    }
    fs::remove_dir(directory).unwrap();
}

fn history(config: EngineConfig, seed: &str) {
    // Equal byte lengths separate copying costs from finding word boundaries.
    for (kind, initial_text) in [
        ("empty", String::new()),
        ("prose", "please confirm. ".repeat(14336)),
        ("unbroken", "日🙂".repeat(32768)),
    ] {
        let mut host = HostImeSession::new(EngineConfig {
            initial_text,
            ..config.clone()
        });
        let before = host.activate();
        let mut times = Vec::with_capacity(1000);
        for i in 0..1050 {
            let started = Instant::now();
            let update = black_box(host.replace_marked_text(seed, InputSource::HardwareKeyboard));
            let elapsed = started.elapsed().as_nanos();
            if i >= 50 {
                times.push(elapsed);
            }
            assert_eq!(update.marked_text, seed);
            assert_eq!(update.committed_text, before.committed_text);
        }
        times.sort_unstable();
        println!(
            "{}",
            serde_json::json!({
                "history": kind, "history_bytes": before.committed_text.len(),
                "p50_us": times[500] as f64 / 1000.,
                "p95_us": times[950] as f64 / 1000.
            })
        );
    }
}

fn mixed(config: EngineConfig, seed: &str, learned: bool) {
    let mut engine = XRTabletImeEngine::new(config);
    engine.enable_ibus_candidate_mix();
    if learned {
        engine.replace_seed(seed);
        let word = engine
            .candidates()
            .iter()
            .position(|row| row.kind == CandidateKind::Word && row.text != seed)
            .expect("fixture must offer a local word");
        engine.select_candidate(word);
        assert!(engine.commit(CommitOptions { force: true }).ok);
        engine.clear_session_context();
    }
    assert_eq!(engine.preference_count(), usize::from(learned));
    // Each batch ends on the full ASCII seed for all three language fixtures.
    let mut batch = |edits: usize| {
        let mut rows = 0;
        let start = Instant::now();
        for i in 0..edits {
            engine.replace_seed(black_box(&seed[..=i % seed.len()]));
            rows += black_box(engine.candidates()).len();
        }
        (start.elapsed().as_nanos(), rows)
    };
    let _ = batch(140);
    let mut times = [0; 5];
    let mut rows = 0;
    for time in &mut times {
        (*time, rows) = batch(980);
    }
    times.sort_unstable();
    assert_eq!(engine.marked_text(), seed);
    println!(
        "{}",
        serde_json::json!({
            "language": engine.active_language(), "preferences": engine.preference_count(),
            "edits": 980, "rows": rows, "median_ns": times[2]
        })
    );
}

fn soak(config: EngineConfig, seed: &str) {
    let mut host = HostImeSession::new(config);
    for session in 1..=32 {
        let mut expected = String::new();
        assert!(host.activate().committed_text.is_empty());
        for index in 0..1024 {
            let text = &seed[..=index % seed.len()];
            let draft = host.replace_marked_text(text, InputSource::HardwareKeyboard);
            assert_eq!(draft.marked_text, text);
            assert_eq!(draft.committed_text, expected);
            if index % 4 == 3 {
                expected.push_str(&draft.draft_text);
                let (result, update) = host.commit_selected(CommitOptions { force: true });
                assert!(result.ok);
                assert_eq!(update.committed_text, expected);
                assert!(update.marked_text.is_empty());
            }
        }
        let end = host.deactivate();
        assert!(!end.active && end.committed_text.is_empty() && end.marked_text.is_empty());
        if session == 1 || session % 8 == 0 {
            println!(
                "{}",
                serde_json::json!({
                    "edits": session * 1024, "commits": session * 256,
                    "anonymous_kib": anonymous_kib()
                })
            );
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, language] = args.as_slice() else {
        panic!("expected a mode and language");
    };
    let seed = match language.as_str() {
        "en" => "plea",
        "zh-Hans" => "nihao",
        "ja" => "nihongo",
        _ => panic!("expected en, zh-Hans or ja"),
    };
    let config = EngineConfig {
        default_language: language.clone(),
        ..Default::default()
    };
    match mode.as_str() {
        "builtin" | "packs" | "disabled" => startup(config, seed, mode),
        "history" => history(config, seed),
        "mixed" | "learned" => mixed(config, seed, mode == "learned"),
        "soak" => soak(config, seed),
        _ => panic!("expected builtin, packs, disabled, history or soak"),
    }
}
