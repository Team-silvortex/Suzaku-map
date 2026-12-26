#![cfg(target_os = "linux")]
//! Deliberately malformed local evaluators exercise the host protocol, not the
//! Lese compiler. The explicit real-evaluator acceptance script is separate.
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use suzaku_map::leselang::{
    CompileDiagnostics, RunOptions, WorkerOptions, preview_settings, preview_settings_configured,
    run, run_configured, run_with_arguments, worker_check,
};

struct WorkerFixture(PathBuf);
impl WorkerFixture {
    // A concurrent fork can inherit a writer until exec closes it, making a
    // newly written executable intermittently fail with ETXTBSY. Only the
    // fixture data varies. No worker launch is retried or serialized.
    fn prepare(dir: PathBuf, source: String) -> Self {
        fs::write(dir.join("worker.py"), source).unwrap();
        std::os::unix::fs::symlink(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/leselang-worker.py"
            ),
            dir.join("worker"),
        )
        .unwrap();
        Self(dir)
    }

    fn discovery(body: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "suzaku-leselang-discovery-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        // Python may coerce an empty locale at startup, but no parent variable
        // is inherited. stdin must contain no start/source/data/grant payload.
        let source = format!(
            "#!/usr/bin/python3\nimport json,sys,os\nassert sys.argv[1:]==['--describe-operations']\nassert set(os.environ)<=set(['LC_CTYPE'])\nos.set_blocking(0,False)\ntry:\n assert os.read(0,1)==b''\nexcept BlockingIOError:\n pass\n{body}\n"
        );
        Self::prepare(dir, source)
    }

    fn check(&self) -> Result<Value, String> {
        worker_check(&self.0.join("worker"), std::time::Duration::from_secs(3))
    }

    fn new(body: &str) -> Self {
        Self::scripted("", body)
    }

    fn scripted(before_start: &str, body: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "suzaku-leselang-wire-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        let source = format!(
            "#!/usr/bin/python3\nimport json,sys\n{before_start}\nstart=json.loads(sys.stdin.readline())\n\ndef emit(frame):\n print(json.dumps(frame),flush=True)\n\ndef req(n,op,args,letter='a'):\n request=dict(transport_version=1,**start['scope'],request_id=n,budget_ms=1000,operation=op,arguments=args)\n emit(dict(agent_worker_version=4,kind='request',challenge=letter*64,request=request))\n return json.loads(sys.stdin.readline())\n\ndef report(effects=0,result=None):\n if result is None: result=dict(type='integer',value='42')\n inner=dict(schema_version=1,kind='operation_task_run',profile='lese.operations',result=result,effects=effects,fuel_remaining=9990)\n emit(dict(agent_worker_version=4,kind='report',report_json=json.dumps(inner)))\n\n{body}\n"
        );
        Self::prepare(dir, source)
    }
    fn execute(&self, grants: &[&str]) -> Result<Value, String> {
        run(
            &self.0.join("worker"),
            "fn main() = 42",
            RunOptions {
                grants: grants.iter().map(|g| (*g).into()).collect(),
                draft: "hel".into(),
                ..RunOptions::default()
            },
        )
    }
}

// Schema-1 scalar binding, not embedding's larger default catalog. Keep all
// capacities explicit so missing fields do not acquire host-side defaults.
fn capabilities() -> Value {
    json!({
        "schema_version":1,"kind":"scalar_worker_capabilities","agent_worker_version":4,
        "profiles":["lese.operations","javascript.operations"],"default_profile":"javascript.operations",
        "entry":{"name":"main","arguments":"named_strings","max_arguments":8,"max_argument_bytes":4096,"max_total_argument_bytes":16384,"allow_nul":false},
        "catalog":{"min_operations":1,"max_operations":32,"max_parameters_per_operation":8,"max_identifier_bytes":64,"max_qualified_name_bytes":128},
        "scalar_encodings":{"integer":"canonical_u64_decimal_string","boolean":"boolean","string":"string","none":"null","optional_string":"string_or_null","string_list":"string_array"},
        "limits":{"max_source_bytes":16384,"max_scalar_string_bytes":4096,"max_string_list_items":64,"max_string_list_total_bytes":4096,"initial_fuel":10000,"max_requests":256,"max_start_frame_bytes":131072,"max_exchange_frame_bytes":65536,"max_inner_message_bytes":32768,"max_report_json_bytes":131072,"max_terminal_frame_bytes":524288,"exchange_timeout_ms":5000}
    })
}

fn check_capabilities(description: &Value) -> Result<Value, String> {
    WorkerFixture::discovery(&format!("print({:?},flush=True)", description.to_string())).check()
}

#[test]
fn worker_discovery_reports_separate_target_capacity_without_input_or_authority() {
    let summary = check_capabilities(&capabilities()).unwrap();
    assert_eq!(
        summary,
        json!({
            "ok":true,"mode":"worker_capabilities_only","schema_version":1,"agent_worker_version":4,
            "profile":"lese.operations","entry":{"name":"main","arguments":"named_strings"},
            "worker_features":{"compile_diagnostics_v1":false,"compile_diagnostics_v2":false,"execution_profile_v1":false},
            "targets":{"local":{"operations":27,"worker_capacity":32,"remaining":5},"native":{"operations":29,"worker_capacity":32,"remaining":3},
                       "settings":{"operations":5,"worker_capacity":32,"remaining":27},
                       "keyboard":{"operations":7,"worker_capacity":32,"remaining":25}},
            "host_max_requests":64,"authorization_granted":false,"worker_origin_verified":false,"native_attached":false
        })
    );
    let mut minimal = capabilities();
    minimal["catalog"]["max_operations"] = json!(29);
    minimal["catalog"]["min_operations"] = json!(27);
    minimal["limits"]["max_requests"] = json!(64);
    let bounded = check_capabilities(&minimal).unwrap();
    assert_eq!(bounded["targets"]["local"]["remaining"], 2);
    assert_eq!(bounded["targets"]["native"]["remaining"], 0);
    assert_eq!(
        bounded["targets"]["keyboard"],
        json!({"supported":false,"reason":"insufficient_worker_catalog_capacity"})
    );
    assert_eq!(
        bounded["targets"]["settings"],
        json!({"supported":false,"reason":"insufficient_worker_catalog_capacity"})
    );
    let mut extended = capabilities();
    extended["private_diagnostic"] = json!("not-for-output");
    extended["entry"]["extra"] = json!("not-for-output");
    assert_eq!(check_capabilities(&extended).unwrap(), summary);
}

#[test]
fn worker_discovery_reports_optional_features_independently_without_echoing_metadata() {
    let mut description = capabilities();
    let mut expected = check_capabilities(&description).unwrap();
    description["compile_diagnostics"] = json!(["v1", "not-for-output"]);
    description["execution_profile"] = json!(["v1", false]);
    expected["worker_features"]["compile_diagnostics_v1"] = json!(true);
    assert_eq!(check_capabilities(&description).unwrap(), expected);

    description["execution_profile"] = json!(["v1"]);
    expected["worker_features"]["execution_profile_v1"] = json!(true);
    assert_eq!(check_capabilities(&description).unwrap(), expected);

    description["compile_diagnostics"] = json!(["v2", "v1"]);
    expected["worker_features"]["compile_diagnostics_v2"] = json!(true);
    assert_eq!(check_capabilities(&description).unwrap(), expected);
    expected["worker_features"]["compile_diagnostics_v1"] = json!(false);
    description["compile_diagnostics"] = json!(["v2"]);
    assert_eq!(check_capabilities(&description).unwrap(), expected);
    expected["worker_features"]["compile_diagnostics_v2"] = json!(false);
    for malformed in [json!(["v2", "v2"]), json!(["v2", 1]), json!(["v20", "V2"])] {
        description["compile_diagnostics"] = malformed;
        assert_eq!(check_capabilities(&description).unwrap(), expected);
    }
}

#[test]
fn worker_discovery_rejects_missing_wrongly_typed_and_incompatible_fields() {
    for (pointer, replacement) in [
        ("/schema_version", json!(2)),
        ("/schema_version", json!(1.0)),
        ("/kind", json!("private-not-capabilities")),
        ("/agent_worker_version", json!(3)),
        ("/profiles", json!(["javascript.operations"])),
        ("/profiles", json!(["lese.operations", 1])),
        ("/profiles", json!(["lese.operations", "lese.operations"])),
        ("/default_profile", json!("not-listed")),
        ("/entry/name", json!("other")),
        ("/entry/arguments", json!("typed")),
        ("/entry/allow_nul", json!(true)),
        ("/catalog/min_operations", json!(0)),
        ("/catalog/min_operations", json!(28)),
        ("/catalog/max_operations", json!(24)),
        ("/catalog/max_operations", json!(25)),
        ("/catalog/max_operations", json!(26)),
        ("/catalog/max_operations", json!(27)),
        ("/catalog/max_operations", json!(28)),
        ("/catalog/max_operations", json!(32.0)),
        ("/scalar_encodings/integer", json!("number")),
        ("/limits/initial_fuel", json!(10001)),
        ("/limits/initial_fuel", json!(9999)),
        ("/limits/exchange_timeout_ms", json!(5001)),
    ] {
        let mut description = capabilities();
        *description.pointer_mut(pointer).unwrap() = replacement;
        let error = check_capabilities(&description).unwrap_err();
        assert!(!error.contains("private"), "{pointer}");
    }
    // The baseline fixture contains only required fields, including defaults
    // and all scalar encodings. Missing values must not gain a fallback.
    let original = capabilities();
    for (top, value) in original.as_object().unwrap() {
        let mut description = original.clone();
        description.as_object_mut().unwrap().remove(top);
        assert!(check_capabilities(&description).is_err(), "missing {top}");
        if let Some(fields) = value.as_object() {
            for field in fields.keys() {
                let mut description = original.clone();
                description[top].as_object_mut().unwrap().remove(field);
                assert!(
                    check_capabilities(&description).is_err(),
                    "missing {top}.{field}"
                );
            }
        }
    }
}

#[test]
fn worker_discovery_requires_all_host_capacities_without_raising_host_limits() {
    for (object, key) in [
        ("entry", "max_arguments"),
        ("entry", "max_argument_bytes"),
        ("entry", "max_total_argument_bytes"),
        ("catalog", "max_parameters_per_operation"),
        ("catalog", "max_identifier_bytes"),
        ("catalog", "max_qualified_name_bytes"),
        ("limits", "max_source_bytes"),
        ("limits", "max_scalar_string_bytes"),
        ("limits", "max_string_list_items"),
        ("limits", "max_string_list_total_bytes"),
        ("limits", "max_requests"),
        ("limits", "max_start_frame_bytes"),
        ("limits", "max_exchange_frame_bytes"),
        ("limits", "max_inner_message_bytes"),
        ("limits", "max_report_json_bytes"),
        ("limits", "max_terminal_frame_bytes"),
    ] {
        for replacement in [json!(0), json!("999999"), json!(false)] {
            let mut description = capabilities();
            description[object][key] = replacement;
            assert!(check_capabilities(&description).is_err(), "{object}.{key}");
        }
    }
}

#[test]
fn worker_discovery_rejects_duplicate_keys_and_never_echoes_raw_metadata() {
    for raw in [
        capabilities().to_string().replacen(
            "\"schema_version\":1",
            "\"schema_version\":1,\"schema_version\":1",
            1,
        ),
        capabilities().to_string().replacen(
            "\"name\":\"main\"",
            "\"name\":\"main\",\"name\":\"private\"",
            1,
        ),
        "{malformed-private}".to_owned(),
    ] {
        assert_eq!(
            WorkerFixture::discovery(&format!("print({raw:?},flush=True)"))
                .check()
                .unwrap_err(),
            "invalid_worker_json"
        );
    }
}

#[test]
fn discovery_requires_exact_single_record_zero_exit_and_bounded_completion() {
    let emit = format!("print({:?},flush=True)", capabilities().to_string());
    for body in [
        format!("{emit}\nsys.exit(7)"),
        format!("{emit}\nprint('private extra record',flush=True)"),
        format!("{emit}\nprint('private stderr',file=sys.stderr)\nsys.exit(2)"),
        "sys.exit(19)".into(),
        "sys.exit(0)".into(),
        format!("sys.stdout.write({:?})", capabilities().to_string()),
        "print('private oversized'+('x'*524288),flush=True)".into(),
    ] {
        let error = WorkerFixture::discovery(&body).check().unwrap_err();
        assert!(!error.contains("private"));
    }
    for body in [
        "import time; time.sleep(5)".to_owned(),
        format!("{emit}\nimport time; time.sleep(5)"),
    ] {
        let worker = WorkerFixture::discovery(&body);
        let start = std::time::Instant::now();
        let error = worker_check(
            &worker.0.join("worker"),
            std::time::Duration::from_millis(150),
        )
        .unwrap_err();
        assert!(error.contains("deadline"));
        assert!(start.elapsed() < std::time::Duration::from_secs(2));
    }
}

#[test]
fn request_frame_byte_boundary_includes_terminating_lf() {
    for (payload_bytes, accepted) in [(65535, true), (65536, false)] {
        let worker = WorkerFixture::new(&format!(
            "request=dict(transport_version=1,**start['scope'],request_id=1,budget_ms=1000,operation='suzaku.revision',arguments={{}})\nframe=json.dumps(dict(agent_worker_version=4,kind='request',challenge='a'*64,request=request))\nprint(frame+' '*({payload_bytes}-len(frame)),flush=True)\nsys.stdin.readline()\nreport(1)"
        ));
        let result = worker.execute(&["suzaku.read"]);
        if accepted {
            assert_eq!(result.unwrap()["effects"], 1);
        } else {
            assert_eq!(result.unwrap_err(), "oversized_worker_request");
        }
    }
}
impl Drop for WorkerFixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn real_host_dispatches_bounded_requests_and_observes_its_own_result() {
    let worker = WorkerFixture::new(
        "assert req(1,'suzaku.language.set',dict(language='zh-Hans',revision='0'),'a')['reply']['value']=='1'\nassert req(2,'suzaku.draft.replace',dict(text='nihao',revision='1'),'b')['reply']['value']=='2'\nassert '你好' in req(3,'suzaku.candidates.list',{},'c')['reply']['value']\nreport(3,dict(type='string',value='done'))",
    );
    let output = worker
        .execute(&["suzaku.read", "suzaku.edit", "suzaku.language"])
        .unwrap();
    assert_eq!(output["mode"], "isolated_local");
    assert_eq!(output["seed"], "nihao");
    assert_eq!(output["language"], "zh-Hans");
    assert_eq!(output["revision"], "2");
    assert_eq!(output["effects"], 3);
    assert!(
        output["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "你好")
    );
}

#[test]
fn settings_preview_publishes_only_the_state_of_the_isolated_host() {
    let worker = WorkerFixture::new(
        r#"
assert start['scope']['window']=='suzaku_settings_preview'
assert [op['name'] for op in start['operations']]==['suzaku.settings.revision','suzaku.completion.read','suzaku.completion.set','suzaku.settings.language.set','suzaku.translation.prepare']
assert start['arguments']=={'choice':'deep'}
assert start['grants']==['suzaku.read','suzaku.completion']
assert req(1,'suzaku.settings.revision',{})['reply']['value']=='0'
assert req(2,'suzaku.completion.set',dict(mode='deep',revision='0'),'b')['reply']['value']=='1'
assert req(3,'suzaku.completion.read',{},'c')['reply']['value']=='deep'
report(3,dict(type='string',value='other evaluator result'))
"#,
    );
    let output = preview_settings(
        &worker.0.join("worker"),
        include_str!("../examples/leselang/completion-mode.lese"),
        &["suzaku.read".into(), "suzaku.completion".into()],
        std::time::Duration::from_secs(3),
        vec![("choice".into(), "deep".into())],
    )
    .unwrap();
    assert_eq!(output["mode"], "isolated_settings_preview");
    assert_eq!(output["completion_mode"], "deep");
    assert!(output["input_language"].is_null());
    assert!(output["translation_target"].is_null());
    assert_eq!(output["revision"], "1");
    assert_eq!(output["effects"], 3);
    assert_eq!(output["persisted"], false);
    assert!(output.get("seed").is_none());
    assert_eq!(
        worker.execute(&["suzaku.completion"]).unwrap_err(),
        "invalid_grant"
    );
}

#[test]
fn settings_host_rechecks_target_revision_and_effect_count() {
    for (body, error) in [
        (
            "req(1,'suzaku.seed.read',{})",
            "operation_unavailable_for_target",
        ),
        (
            "req(1,'suzaku.settings.language.set',dict(language='ja',revision='0'))",
            "capability_denied",
        ),
        (
            "req(1,'suzaku.translation.prepare',dict(target='pt',revision='0'))",
            "capability_denied",
        ),
        (
            "req(1,'suzaku.completion.set',dict(mode='deep',revision='1'))",
            "stale_revision",
        ),
        (
            "req(1,'suzaku.completion.set',dict(mode='deep',revision='0'))\nreport(0)",
            "invalid_worker_report",
        ),
    ] {
        let worker = WorkerFixture::new(body);
        let result = preview_settings(
            &worker.0.join("worker"),
            "fn main() = 42",
            &["suzaku.read".into(), "suzaku.completion".into()],
            std::time::Duration::from_secs(3),
            vec![],
        );
        assert_eq!(result.unwrap_err(), error);
    }
}

#[test]
fn host_checks_authority_even_when_a_worker_ignores_the_declared_grants() {
    let worker = WorkerFixture::new(
        "req(1,'suzaku.draft.replace',dict(text='private synthetic text',revision='0'))\nreport(1)",
    );
    let error = worker.execute(&[]).unwrap_err();
    assert_eq!(error, "capability_denied");
    assert!(!error.contains("private synthetic text"));
}

#[test]
fn stale_foreign_or_nonconsecutive_requests_never_produce_a_success_report() {
    for mutation in [
        "request['window']='foreign'",
        "request['epoch']='old'",
        "request['session']='foreign'",
        "request['request_id']=2",
        "request['request_id']=1.0",
        "request['transport_version']=2",
        "request['budget_ms']=0",
        "request['budget_ms']=5001",
        "request['force']=True",
    ] {
        let worker = WorkerFixture::new(&format!(
            "request=dict(transport_version=1,**start['scope'],request_id=1,budget_ms=1000,operation='suzaku.draft.read',arguments={{}})\n{mutation}\nemit(dict(agent_worker_version=4,kind='request',challenge='a'*64,request=request))\nsys.stdin.readline()\nreport(1)"
        ));
        assert!(worker.execute(&["suzaku.read"]).is_err(), "{mutation}");
    }
}

#[test]
fn repeated_challenges_and_effect_overruns_are_rejected() {
    let worker =
        WorkerFixture::new("req(1,'suzaku.revision',{})\nreq(2,'suzaku.revision',{})\nreport(2)");
    assert_eq!(
        worker.execute(&["suzaku.read"]).unwrap_err(),
        "invalid_challenge"
    );
    let worker = WorkerFixture::new(
        "for n in range(1,66):\n request=dict(transport_version=1,**start['scope'],request_id=n,budget_ms=1000,operation='suzaku.revision',arguments={})\n emit(dict(agent_worker_version=4,kind='request',challenge=format(n,'064x'),request=request))\n json.loads(sys.stdin.readline())\nreport(65)",
    );
    assert_eq!(
        worker.execute(&["suzaku.read"]).unwrap_err(),
        "invalid_request_identity_or_budget"
    );
}

#[test]
fn duplicate_fields_are_not_lost_during_json_projection() {
    for raw in [
        r#"{"agent_worker_version":4,"kind":"report","kind":"error","error":"secret"}"#,
        r#"{"agent_worker_version":4,"kind":"report","report_json":"{\"schema_version\":1,\"schema_version\":2}"}"#,
    ] {
        let worker = WorkerFixture::new(&format!("print({raw:?},flush=True)"));
        assert_eq!(worker.execute(&[]).unwrap_err(), "invalid_worker_json");
    }
    let worker = WorkerFixture::new(
        r#"emit(dict(agent_worker_version=4,kind='report',report_json='{"schema_version":1,"schema_version":2}'))"#,
    );
    assert_eq!(worker.execute(&[]).unwrap_err(), "invalid_worker_json");
}

#[test]
fn success_requires_correct_report_actual_zero_exit_and_no_trailing_output() {
    for body in [
        "report(1)",
        "report(0,dict(type='integer',value=42))",
        "report(0,dict(type='integer',value='01'))",
        "report(0,dict(type='string',value='x'*4097))",
        "report(); print('trailing',flush=True)",
        "report(); sys.exit(7)",
        "sys.exit(0)",
    ] {
        assert!(WorkerFixture::new(body).execute(&[]).is_err(), "{body}");
    }
    let report = WorkerFixture::new("report()").execute(&[]).unwrap();
    assert_eq!(report["evaluator"]["result"]["value"], "42");
}

#[test]
fn evaluator_source_errors_and_stderr_never_leak_into_the_cli_error() {
    let worker = WorkerFixture::new(
        "print('sensitive fixture diagnostic',file=sys.stderr)\nemit(dict(agent_worker_version=4,kind='error',error='private fixture source'))",
    );
    assert_eq!(worker.execute(&[]).unwrap_err(), "leselang_worker_rejected");
}

#[test]
fn named_task_arguments_reach_the_worker_as_data_not_source_or_authority() {
    let source = "fn main(content: string, empty: string) = content";
    let value = "你好 日本語\n\t--allow=suzaku.edit fn main() = 42\"\\=😀";
    let worker = WorkerFixture::new(&format!(
        "assert start['source']=={source:?}\nassert start['arguments']=={{'content':{value:?},'empty':''}}\nassert start['grants']==[]\nreport(0,dict(type='string',value=start['arguments']['content']))"
    ));
    let report = run_with_arguments(
        &worker.0.join("worker"),
        source,
        RunOptions {
            draft: "hel".into(),
            ..RunOptions::default()
        },
        vec![
            ("content".into(), value.into()),
            ("empty".into(), String::new()),
        ],
    )
    .unwrap();
    assert_eq!(report["evaluator"]["result"]["value"], value);
    assert_eq!(report["effects"], 0);
    assert_eq!(report["revision"], "0");
    assert_eq!(report["seed"], "hel");
    assert!(report.get("arguments").is_none());
}

#[test]
fn named_task_arguments_are_per_run_and_empty_arguments_keep_legacy_behavior() {
    let worker = WorkerFixture::new(
        "assert start['source']=='fn main(content: string) = content'\nassert start['grants']==[]\nreport(0,dict(type='string',value=start['arguments']['content']))",
    );
    for text in ["first", "second", ""] {
        let report = run_with_arguments(
            &worker.0.join("worker"),
            "fn main(content: string) = content",
            RunOptions::default(),
            vec![("content".into(), text.into())],
        )
        .unwrap();
        assert_eq!(report["evaluator"]["result"]["value"], text);
        assert_eq!(report["effects"], 0);
    }
    let legacy = WorkerFixture::new("assert start['arguments']=={}\nreport()");
    assert_eq!(
        run_with_arguments(
            &legacy.0.join("worker"),
            "fn main() = 42",
            RunOptions::default(),
            vec![]
        )
        .unwrap()["evaluator"],
        legacy.execute(&[]).unwrap()["evaluator"]
    );
}

const EXTENSIONS: WorkerOptions = WorkerOptions {
    compile_diagnostics: Some(CompileDiagnostics::V2),
    execution_profile: true,
};
const READY: &str =
    r#"print('{"agent_worker_version":4,"kind":"profile_ready","profile_version":1}', flush=True)"#;

fn negotiated(description: Value, handshake: &str, body: &str) -> WorkerFixture {
    WorkerFixture::scripted(
        &format!(
            r#"
import os, time
assert set(os.environ) <= {{'LC_CTYPE'}}
with open(__file__ + '.calls','a') as log:
 print(' '.join(sys.argv[1:]),file=log)
if sys.argv[1:]==['--describe-operations']:
 os.set_blocking(0,False)
 try:
  assert os.read(0,1)==b''
 except BlockingIOError:
  pass
 print({description:?}, flush=True)
 sys.exit(0)
assert sys.argv[1:]==['--profile-operations=v1', '--serve']
{handshake}
"#,
            description = description.to_string()
        ),
        body,
    )
}

fn extended_capabilities() -> Value {
    let mut caps = capabilities();
    caps["compile_diagnostics"] = json!(["v1", "v2"]);
    caps["execution_profile"] = json!(["v1"]);
    caps
}

impl WorkerFixture {
    fn measured(&self) -> Result<Value, String> {
        run_configured(
            &self.0.join("worker"),
            "fn main() = 42",
            RunOptions {
                grants: vec!["suzaku.read".into()],
                ..RunOptions::default()
            },
            vec![],
            EXTENSIONS,
        )
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.0.join("worker.py.calls")).unwrap()
    }
}

#[test]
fn opt_ins_stop_before_execution_on_missing_capability_or_wrong_target_capacity() {
    for (key, values, code) in [
        (
            "compile_diagnostics",
            json!(["v1"]),
            "unsupported_compile_diagnostics",
        ),
        (
            "compile_diagnostics",
            json!(["v2", "v2"]),
            "unsupported_compile_diagnostics",
        ),
        (
            "execution_profile",
            json!([]),
            "unsupported_execution_profile",
        ),
    ] {
        let mut caps = extended_capabilities();
        caps[key] = values;
        let fixture = negotiated(caps, READY, "report()");
        assert_eq!(fixture.measured().unwrap_err(), code);
        assert_eq!(fixture.calls(), "--describe-operations\n");
    }
    let mut caps = extended_capabilities();
    caps["catalog"]["min_operations"] = json!(6);
    let fixture = negotiated(caps, READY, "report()");
    let result = preview_settings_configured(
        &fixture.0.join("worker"),
        "fn main() = 42",
        &[],
        std::time::Duration::from_secs(3),
        vec![],
        EXTENSIONS,
    );
    assert_eq!(result.unwrap_err(), "insufficient_worker_catalog_capacity");
    assert_eq!(fixture.calls(), "--describe-operations\n");
}

#[test]
fn only_a_single_exact_ready_can_release_a_profiled_start_without_replay() {
    for message in [
        r#"{"agent_worker_version":4,"kind":"profile_ready","profile_version":2}"#,
        r#"{"agent_worker_version":3,"kind":"profile_ready","profile_version":1}"#,
        r#"{"agent_worker_version":4,"kind":"profile_ready","profile_version":1,"private":0}"#,
        r#"{"agent_worker_version":4,"kind":"profile_ready","profile_version":1,"profile_version":1}"#,
        r#"{"agent_worker_version":4,"kind":"profile_ready","profile_version":1}\nextra"#,
    ] {
        let fixture = negotiated(
            extended_capabilities(),
            &format!(
                "import select\nassert not select.select([0],[],[],0.01)[0]\nprint('{message}', flush=True)"
            ),
            "report()",
        );
        let error = fixture.measured().unwrap_err();
        assert!(!error.contains("private"));
        assert_eq!(
            fixture.calls(),
            "--describe-operations\n--profile-operations=v1 --serve\n"
        );
    }
}

#[test]
fn profile_metadata_cannot_replace_the_report_or_leak_unusable_counters() {
    for profile in [
        "None",
        "{'private':'private'}",
        "dict(compile_ns=7,vm_local_ns=1,exchange_ns=0,exchange_count=0,effects_accepted=1)",
        "dict(compile_ns=7,vm_local_ns=-1,exchange_ns=0,exchange_count=0,effects_accepted=0)",
        "dict(compile_ns=7,vm_local_ns=1,exchange_ns=0,exchange_count=0,effects_accepted=0,private=5)",
    ] {
        let fixture = negotiated(
            extended_capabilities(),
            READY,
            &format!(
                r#"
assert start['compile_diagnostics']=='v2'
original=emit
def emit(frame):
 frame['worker_profile']={profile}
 original(frame)
report()
"#
            ),
        );
        let report = fixture.measured().unwrap();
        assert_eq!(report.get("worker_profile"), Some(&Value::Null));
        assert!(!report.to_string().contains("private"));
        assert_eq!(report["evaluator"]["result"]["value"], "42");
    }
    for body in [
        "report(1)",
        "report()\nsys.exit(4)",
        "report()\nreport()",
        "report()\nprint('extra',end='')",
    ] {
        assert!(
            negotiated(extended_capabilities(), READY, body)
                .measured()
                .is_err()
        );
    }
}

#[test]
fn compile_reasons_are_redacted_and_only_allowed_before_the_first_exchange() {
    let terminal = r#"
emit(dict(agent_worker_version=4,kind='error',error='private',
          diagnostic=dict(phase='compile',code='control_source_rejected',reason='node_limit')))
"#;
    let fixture = negotiated(extended_capabilities(), READY, terminal);
    assert_eq!(
        fixture.measured().unwrap_err(),
        "leselang_control_node_limit"
    );
    let late = format!("req(1,'suzaku.revision',{{}})\n{terminal}");
    let fixture = negotiated(extended_capabilities(), READY, &late);
    assert_eq!(
        fixture.measured().unwrap_err(),
        "invalid_compile_diagnostic"
    );
    let unknown = terminal.replace("node_limit", "private");
    let fixture = negotiated(extended_capabilities(), READY, &unknown);
    assert_eq!(
        fixture.measured().unwrap_err(),
        "invalid_compile_diagnostic"
    );
    assert_eq!(
        WorkerFixture::new(terminal).execute(&[]).unwrap_err(),
        "invalid_fields"
    );
}

#[test]
fn task_invocation_checks_each_read_order_revision_and_final_value() {
    use suzaku_map::leselang::{interface, registry::Target};
    let revision = "req(1,'suzaku.revision',{})";
    let candidates = "req(2,'suzaku.candidates.list_at',dict(revision='0'),'b')";
    for (body, expected) in [
        (
            "req(1,'suzaku.draft.read',{})".into(),
            "unexpected_task_step",
        ),
        (
            "req(1,'suzaku.candidates.list_at',dict(revision='0'))".into(),
            "unexpected_task_step",
        ),
        (
            format!("{revision}\nreq(2,'suzaku.candidates.list_at',dict(revision='1'),'b')"),
            "unexpected_task_step",
        ),
        (
            format!("{revision}\n{candidates}\nreq(3,'suzaku.seed.read',{{}},'c')"),
            "unexpected_task_step",
        ),
        (format!("{revision}\nreport(1)"), "unverified_task_result"),
        (
            format!(
                "{revision}\n{candidates}\nreport(2,dict(type='string_list',value=['forged']))"
            ),
            "unverified_task_result",
        ),
    ] {
        let fixture = WorkerFixture::new(&body);
        let err = interface::invoke(
            &fixture.0.join("worker"),
            Target::Local,
            "preview_candidates",
            RunOptions {
                grants: vec!["suzaku.read".into()],
                ..RunOptions::default()
            },
            WorkerOptions::default(),
        )
        .unwrap_err();
        assert_eq!(err, expected, "{body}");
    }
}

#[test]
fn native_invocation_unknown_tasks_and_extra_grants_are_rejected_before_discovery() {
    use suzaku_map::leselang::{interface, registry::Target};
    let fixture = negotiated(extended_capabilities(), READY, "report()");
    for (target, task, grants, error) in [
        (
            Target::Native,
            "read_draft",
            vec!["suzaku.read"],
            "operation_unavailable_for_target",
        ),
        (
            Target::Local,
            "read_draft",
            vec![],
            "task_requires_read_only_grant",
        ),
        (
            Target::Local,
            "read_draft",
            vec!["suzaku.edit", "suzaku.read"],
            "task_requires_read_only_grant",
        ),
        (
            Target::Settings,
            "read_seed",
            vec!["suzaku.read"],
            "unknown_task",
        ),
        (
            Target::Local,
            "suzaku.draft.read()",
            vec!["suzaku.read"],
            "unknown_task",
        ),
    ] {
        let err = interface::invoke(
            &fixture.0.join("worker"),
            target,
            task,
            RunOptions {
                grants: grants.into_iter().map(String::from).collect(),
                ..RunOptions::default()
            },
            EXTENSIONS,
        )
        .unwrap_err();
        assert_eq!(err, error);
    }
    assert!(!fixture.0.join("worker.py.calls").exists());
}

#[test]
fn a_late_profile_handshake_cannot_start_or_retry_a_task() {
    let fixture = negotiated(
        extended_capabilities(),
        &format!("time.sleep(5)\n{READY}"),
        "report()",
    );
    let result = run_configured(
        &fixture.0.join("worker"),
        "fn main() = 42",
        RunOptions {
            timeout: std::time::Duration::from_millis(450),
            ..RunOptions::default()
        },
        vec![],
        EXTENSIONS,
    );
    assert!(result.unwrap_err().contains("deadline"));
    assert_eq!(
        fixture.calls(),
        "--describe-operations\n--profile-operations=v1 --serve\n"
    );
}
