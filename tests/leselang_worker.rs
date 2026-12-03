#![cfg(target_os = "linux")]
//! Deliberately malformed local evaluators exercise the host protocol, not the
//! Lese compiler. The explicit real-evaluator acceptance script is separate.
use serde_json::Value;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use suzaku_map::leselang::{RunOptions, run, run_with_arguments};

struct WorkerFixture(PathBuf);
impl WorkerFixture {
    fn new(body: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "suzaku-leselang-wire-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        let source = format!(
            "#!/usr/bin/python3\nimport json,sys\nstart=json.loads(sys.stdin.readline())\n\ndef emit(frame):\n print(json.dumps(frame),flush=True)\n\ndef req(n,op,args,letter='a'):\n request=dict(transport_version=1,**start['scope'],request_id=n,budget_ms=1000,operation=op,arguments=args)\n emit(dict(agent_worker_version=4,kind='request',challenge=letter*64,request=request))\n return json.loads(sys.stdin.readline())\n\ndef report(effects=0,result=None):\n if result is None: result=dict(type='integer',value='42')\n inner=dict(schema_version=1,kind='operation_task_run',profile='lese.operations',result=result,effects=effects,fuel_remaining=9990)\n emit(dict(agent_worker_version=4,kind='report',report_json=json.dumps(inner)))\n\n{body}\n"
        );
        fs::write(dir.join("worker"), source).unwrap();
        fs::set_permissions(dir.join("worker"), fs::Permissions::from_mode(0o700)).unwrap();
        Self(dir)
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
