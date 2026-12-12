use super::*;
use crate::ime::companion::NativeCandidate;
use serde_json::json;
use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    sync::atomic::AtomicU64,
};

fn frame() -> NativeComposition {
    NativeComposition {
        host: "b59c20b6-82a7-44a7-87c9-7254f9cfc5de".into(),
        context: 12,
        revision: 41,
        focused: true,
        private: false,
        cursor: None,
        language: "en".into(),
        seed: "hel".into(),
        selected: 0,
        candidates: ["hello", "help"]
            .map(|text| NativeCandidate {
                text: text.into(),
                label: text.into(),
                ..Default::default()
            })
            .into(),
    }
}

fn grants() -> Vec<String> {
    vec!["suzaku.read".into(), "suzaku.edit".into()]
}

fn error<T>(result: Result<T, &'static str>) -> &'static str {
    match result {
        Ok(_) => panic!("expected rejection"),
        Err(code) => code,
    }
}

fn finish(session: &mut NativeSession) -> Result<NativeEditReceipt, &'static str> {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match session.poll() {
            Ok(Some(receipt)) => return Ok(receipt),
            Err(code) if !session.is_pending() => return Err(code),
            _ => {}
        }
        assert!(Instant::now() < deadline, "owned worker must finish");
        std::thread::sleep(Duration::from_millis(1));
    }
}

struct Endpoint {
    directory: PathBuf,
    path: PathBuf,
    listener: UnixListener,
}

impl Endpoint {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "suzaku-lese-session-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("host.sock");
        let listener = match UnixListener::bind(&path) {
            Ok(listener) => listener,
            Err(error) => {
                // A restricted environment may deny bind. Do not leave the
                // newly created empty fixture directory behind on that path.
                std::fs::remove_dir(&directory).unwrap();
                panic!("fixture bind failed: {error}");
            }
        };
        listener.set_nonblocking(true).unwrap();
        Self {
            directory,
            path,
            listener,
        }
    }

    fn accept(&self) -> std::os::unix::net::UnixStream {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    return stream;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "owned endpoint must receive");
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(error) => panic!("fixture accept failed: {error}"),
            }
        }
    }

    fn assert_no_connection(&self) {
        assert_eq!(
            self.listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}

impl Drop for Endpoint {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).unwrap();
        std::fs::remove_dir(&self.directory).unwrap();
    }
}

#[test]
fn reads_and_rejections_never_connect_or_infer_grants() {
    let endpoint = Endpoint::new();
    let initial = frame();
    let mut denied = NativeSession::new_at(&endpoint.path, &initial, &[]).unwrap();
    assert_eq!(
        error(denied.dispatch("suzaku.seed.read", &json!({}), &initial)),
        "capability_denied"
    );
    assert!(!denied.is_pending());
    let mut session = NativeSession::new_at(&endpoint.path, &initial, &grants()).unwrap();
    match session
        .dispatch("suzaku.seed.read", &json!({}), &initial)
        .unwrap()
    {
        NativeDispatch::Read(value) => assert_eq!(value, "hel"),
        NativeDispatch::Queued => panic!("reads do not queue"),
    }
    assert_eq!(
        error(session.dispatch("suzaku.commit", &json!({}), &initial)),
        "unknown_operation"
    );
    assert_eq!(
        error(NativeSession::new_at(
            Path::new("host.sock"),
            &initial,
            &grants()
        )),
        "native_socket_path_not_absolute"
    );
    assert!(session.poll().unwrap().is_none());
    drop(session);
    drop(denied);
    endpoint.assert_no_connection();
}

#[test]
fn indexed_candidate_metadata_reads_and_rejections_never_open_the_native_socket() {
    use crate::ime::candidate_mix::{CandidateKind, CandidateSource};

    let endpoint = Endpoint::new();
    let mut initial = frame();
    initial.candidates[0].kind = CandidateKind::Word;
    initial.candidates[0].source = CandidateSource::Local;
    initial.candidates[0].weight = 0;
    initial.candidates[1].kind = CandidateKind::Sentence;
    initial.candidates[1].source = CandidateSource::Model;
    initial.candidates[1].weight = 100;
    let before = initial.clone();
    let mut session =
        NativeSession::new_at(&endpoint.path, &initial, &["suzaku.read".into()]).unwrap();
    let mut denied =
        NativeSession::new_at(&endpoint.path, &initial, &["suzaku.edit".into()]).unwrap();
    for (operation, expected) in [
        ("suzaku.candidates.kind", ["word", "sentence"]),
        ("suzaku.candidates.source", ["local", "model"]),
        ("suzaku.candidates.weight", ["0", "100"]),
    ] {
        for (index, value) in expected.into_iter().enumerate() {
            match session
                .dispatch(operation, &json!({"index":index.to_string()}), &initial)
                .unwrap()
            {
                NativeDispatch::Read(result) => assert_eq!(result, json!(value)),
                NativeDispatch::Queued => panic!("metadata reads do not queue"),
            }
            assert!(!session.is_pending());
        }
        assert_eq!(
            error(denied.dispatch(operation, &json!({"index":"0"}), &initial)),
            "capability_denied"
        );
        for (arguments, expected) in [
            (json!({"index":"2"}), "invalid_candidate_index"),
            (json!({"index":0}), "invalid_integer"),
            (json!({"index":"0","revision":"41"}), "invalid_fields"),
        ] {
            assert_eq!(
                error(session.dispatch(operation, &arguments, &initial)),
                expected
            );
        }
    }
    assert_eq!(initial, before);
    assert!(session.poll().unwrap().is_none());
    assert!(!session.is_uncertain());
    drop(session);
    drop(denied);
    endpoint.assert_no_connection();
}

const FENCED_CANDIDATE_READS: [&str; 4] = [
    "suzaku.candidates.list_at",
    "suzaku.candidates.kind_at",
    "suzaku.candidates.source_at",
    "suzaku.candidates.weight_at",
];

fn fenced_candidate_arguments(operation: &str, revision: &str) -> Value {
    if operation == "suzaku.candidates.list_at" {
        json!({"revision":revision})
    } else {
        json!({"index":"0","revision":revision})
    }
}

fn read_scalar(outcome: NativeDispatch) -> Value {
    match outcome {
        NativeDispatch::Read(value) => value,
        NativeDispatch::Queued => panic!("candidate reads never queue edits"),
    }
}

#[test]
fn fenced_candidate_session_reads_and_rejections_never_open_the_native_socket() {
    use crate::ime::candidate_mix::{CandidateKind, CandidateSource};

    let endpoint = Endpoint::new();
    let mut initial = frame();
    initial.candidates[0].kind = CandidateKind::Word;
    initial.candidates[0].source = CandidateSource::Model;
    initial.candidates[0].weight = 100;
    let before = initial.clone();
    let mut session =
        NativeSession::new_at(&endpoint.path, &initial, &["suzaku.read".into()]).unwrap();
    let mut denied =
        NativeSession::new_at(&endpoint.path, &initial, &["suzaku.edit".into()]).unwrap();
    for operation in FENCED_CANDIDATE_READS {
        let arguments = fenced_candidate_arguments(operation, "41");
        let actual = read_scalar(session.dispatch(operation, &arguments, &initial).unwrap());
        let mut unfenced = arguments.clone();
        unfenced.as_object_mut().unwrap().remove("revision");
        assert_eq!(
            actual,
            read_scalar(
                session
                    .dispatch(operation.trim_end_matches("_at"), &unfenced, &initial)
                    .unwrap()
            )
        );
        assert_eq!(
            error(denied.dispatch(operation, &arguments, &initial)),
            "capability_denied"
        );
        for revision in ["40", "42"] {
            assert_eq!(
                error(session.dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, revision),
                    &initial,
                )),
                "stale_revision"
            );
        }
        let mut wrong_type = arguments.clone();
        wrong_type["revision"] = json!(41);
        let mut noncanonical = arguments.clone();
        noncanonical["revision"] = json!("041");
        for invalid in [wrong_type, noncanonical] {
            assert_eq!(
                error(session.dispatch(operation, &invalid, &initial)),
                "invalid_integer"
            );
        }
        let mut extra = arguments.clone();
        extra["force"] = json!(true);
        for invalid in [unfenced, extra] {
            assert_eq!(
                error(session.dispatch(operation, &invalid, &initial)),
                "invalid_fields"
            );
        }
        if operation != "suzaku.candidates.list_at" {
            assert_eq!(
                error(
                    session.dispatch(operation, &json!({"index":"2","revision":"41"}), &initial,)
                ),
                "invalid_candidate_index"
            );
        }
        assert!(!session.is_pending());
        assert!(!denied.is_pending());
        assert!(!session.is_uncertain());
        assert!(session.poll().unwrap().is_none());
    }
    assert_eq!(initial, before);
    drop(session);
    drop(denied);
    endpoint.assert_no_connection();
}

#[test]
fn fenced_candidate_session_empty_and_max_revision_reads_never_connect() {
    let endpoint = Endpoint::new();
    for empty in [false, true] {
        let mut initial = frame();
        initial.revision = u64::MAX;
        if empty {
            initial.seed.clear();
            initial.candidates.clear();
        }
        let before = initial.clone();
        let mut session =
            NativeSession::new_at(&endpoint.path, &initial, &["suzaku.read".into()]).unwrap();
        for operation in FENCED_CANDIDATE_READS {
            let mut arguments = fenced_candidate_arguments(operation, &u64::MAX.to_string());
            let result = session.dispatch(operation, &arguments, &initial);
            if empty && operation != "suzaku.candidates.list_at" {
                assert_eq!(error(result), "invalid_candidate_index");
            } else {
                let actual = read_scalar(result.unwrap());
                arguments.as_object_mut().unwrap().remove("revision");
                assert_eq!(
                    actual,
                    read_scalar(
                        session
                            .dispatch(operation.trim_end_matches("_at"), &arguments, &initial)
                            .unwrap()
                    )
                );
            }
            assert!(!session.is_pending());
            assert!(!session.is_uncertain());
        }
        assert_eq!(initial, before);
        assert!(session.poll().unwrap().is_none());
        drop(session);
    }
    endpoint.assert_no_connection();
}

#[test]
fn fenced_candidate_session_owner_updates_and_cancellation_never_connect() {
    use crate::ime::candidate_mix::CandidateSource;

    let endpoint = Endpoint::new();
    let initial = frame();
    for operation in FENCED_CANDIDATE_READS {
        let mut session =
            NativeSession::new_at(&endpoint.path, &initial, &["suzaku.read".into()]).unwrap();
        read_scalar(
            session
                .dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, "41"),
                    &initial,
                )
                .unwrap(),
        );
        let mut updated = initial.clone();
        updated.revision += 1;
        updated.candidates[0].text = "another candidate at this index".into();
        updated.candidates[0].source = CandidateSource::Model;
        session.observe_frame(&updated).unwrap();
        assert_eq!(
            error(session.dispatch(
                operation,
                &fenced_candidate_arguments(operation, "41"),
                &updated,
            )),
            "stale_revision"
        );
        let arguments = fenced_candidate_arguments(operation, "42");
        read_scalar(session.dispatch(operation, &arguments, &updated).unwrap());
        updated.candidates[0].weight = 99;
        assert_eq!(
            error(session.dispatch(operation, &arguments, &updated)),
            "native_frame_changed_without_revision"
        );
        assert!(session.is_uncertain());
        assert!(!session.is_pending());
        assert_eq!(
            error(session.dispatch(operation, &arguments, &updated)),
            "native_execution_uncertain"
        );
        assert!(session.poll().unwrap().is_none());
        drop(session);
    }
    let mut cancelled =
        NativeSession::new_at(&endpoint.path, &initial, &["suzaku.read".into()]).unwrap();
    cancelled.cancel();
    for operation in FENCED_CANDIDATE_READS {
        assert_eq!(
            error(cancelled.dispatch(
                operation,
                &fenced_candidate_arguments(operation, "41"),
                &initial,
            )),
            "native_execution_uncertain"
        );
    }
    assert!(!cancelled.is_pending());
    drop(cancelled);
    endpoint.assert_no_connection();
}

fn paged_frame(selected: usize) -> NativeComposition {
    let mut current = frame();
    current.candidates = (0..13)
        .map(|index| NativeCandidate {
            text: format!("word{index}"),
            label: format!("word{index}"),
            ..Default::default()
        })
        .collect();
    current.selected = selected;
    current
}

#[test]
fn native_pages_send_one_absolute_select_and_preserve_the_uncommitted_seed() {
    let endpoint = Endpoint::new();
    let mut current = paged_frame(5);
    let mut session = NativeSession::new_at(&endpoint.path, &current, &grants()).unwrap();
    for (operation, index) in [
        ("suzaku.candidates.page_next", 6),
        ("suzaku.candidates.page_next", 12),
        ("suzaku.candidates.page_previous", 6),
        ("suzaku.candidates.page_previous", 0),
    ] {
        let args = json!({"revision": current.revision.to_string()});
        assert!(matches!(
            session.dispatch(operation, &args, &current).unwrap(),
            NativeDispatch::Queued
        ));
        let mut peer = endpoint.accept();
        let mut command = String::new();
        peer.read_to_string(&mut command).unwrap();
        assert_eq!(
            command,
            format!("J{} 12 {} N{index}", current.host, current.revision)
        );
        current.revision += 1;
        current.selected = index;
        writeln!(peer, "1{}", current.to_json()).unwrap();
        drop(peer);
        let receipt = finish(&mut session).unwrap();
        assert_eq!(receipt.frame, current);
        assert_eq!(receipt.frame.seed, "hel");
        assert_eq!(receipt.result, current.revision.to_string());
        assert_eq!(
            error(session.dispatch(operation, &args, &current)),
            "stale_revision"
        );
    }
    assert_eq!(
        error(session.dispatch(
            "suzaku.candidates.page_previous",
            &json!({"revision": current.revision.to_string()}),
            &current,
        )),
        "selection_boundary"
    );
    endpoint.assert_no_connection();
}

#[test]
fn native_adopt_selected_sends_one_absolute_edit_after_the_highlight_changes() {
    let endpoint = Endpoint::new();
    let mut current = paged_frame(5);
    let mut session =
        NativeSession::new_at(&endpoint.path, &current, &["suzaku.edit".into()]).unwrap();
    let name = "suzaku.candidates.adopt_selected";
    current.selected = 6;
    current.revision += 1;
    assert_eq!(
        error(session.dispatch(name, &json!({"revision":"41"}), &current)),
        "stale_revision"
    );
    assert!(!session.is_pending());
    endpoint.assert_no_connection();

    assert!(matches!(
        session
            .dispatch(name, &json!({"revision":"42"}), &current)
            .unwrap(),
        NativeDispatch::Queued
    ));
    let mut peer = endpoint.accept();
    let mut command = String::new();
    peer.read_to_string(&mut command).unwrap();
    assert_eq!(command, format!("J{} 12 42 D6", current.host));
    current.revision += 1;
    current.seed = "word6".into();
    current.selected = 0;
    current.candidates.clear();
    writeln!(peer, "1{}", current.to_json()).unwrap();
    drop(peer);
    let receipt = finish(&mut session).unwrap();
    assert_eq!(receipt.frame, current);
    assert_eq!(receipt.result, "43");
    endpoint.assert_no_connection();
}

#[test]
fn undo_adoption_requires_a_changed_owned_receipt_and_never_retries_as_backspace() {
    let name = "suzaku.candidates.undo_adoption";
    let initial = NativeComposition {
        seed: "hello".into(),
        ..frame()
    };
    let restored = NativeComposition {
        revision: initial.revision + 1,
        seed: "hel".into(),
        ..initial.clone()
    };
    let unchanged = NativeComposition {
        revision: restored.revision,
        ..initial.clone()
    };
    for (reply, accepted) in [
        (format!("1{}\n", restored.to_json()), true),
        (format!("1{}\n", unchanged.to_json()), false),
        ("1".into(), false),
        ("0".into(), false),
    ] {
        let endpoint = Endpoint::new();
        let mut session =
            NativeSession::new_at(&endpoint.path, &initial, &["suzaku.edit".into()]).unwrap();
        assert!(matches!(
            session
                .dispatch(name, &json!({"revision":"41"}), &initial)
                .unwrap(),
            NativeDispatch::Queued
        ));
        let mut peer = endpoint.accept();
        let mut request = String::new();
        peer.read_to_string(&mut request).unwrap();
        assert_eq!(request, format!("J{} 12 41 U", initial.host));
        peer.write_all(reply.as_bytes()).unwrap();
        drop(peer);
        if accepted {
            let receipt = finish(&mut session).unwrap();
            assert_eq!(receipt.frame, restored);
            assert_eq!(receipt.result, "42");
        } else {
            assert_eq!(error(finish(&mut session)), "native_edit_unconfirmed");
            assert!(session.is_uncertain());
        }
        endpoint.assert_no_connection();
    }
}

#[test]
fn native_lese_edit_runs_once_in_background_and_accepts_the_same_connection_receipt() {
    let endpoint = Endpoint::new();
    let initial = frame();
    let mut updated = initial.clone();
    updated.revision += 1;
    updated.seed = "hel界😀 ".into();
    updated.candidates.clear();
    let mut session = NativeSession::new_at(&endpoint.path, &initial, &grants()).unwrap();
    let (seen, requests) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    std::thread::scope(|scope| {
        let server_endpoint = &endpoint;
        let server_result = &updated;
        let server = scope.spawn(move || {
            let mut peer = server_endpoint.accept();
            let mut command = String::new();
            peer.read_to_string(&mut command).unwrap();
            seen.send(command).unwrap();
            wait.recv_timeout(Duration::from_secs(2)).unwrap();
            for chunk in format!("1{}\n", server_result.to_json())
                .as_bytes()
                .chunks(7)
            {
                peer.write_all(chunk).unwrap();
            }
        });
        assert!(matches!(
            session
                .dispatch(
                    "suzaku.draft.append",
                    &json!({"text":"界😀 ", "revision":"41"}),
                    &initial
                )
                .unwrap(),
            NativeDispatch::Queued
        ));
        assert_eq!(
            requests.recv_timeout(Duration::from_secs(2)).unwrap(),
            format!("J{} 12 41 Thel界😀 ", initial.host)
        );
        assert!(
            session.poll().unwrap().is_none(),
            "dispatch never waits for ACK"
        );
        assert_eq!(
            error(session.dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &initial)),
            "native_operation_pending"
        );
        for operation in [
            "suzaku.candidates.kind",
            "suzaku.candidates.source",
            "suzaku.candidates.weight",
        ] {
            assert_eq!(
                error(session.dispatch(operation, &json!({"index":"0"}), &initial)),
                "native_operation_pending"
            );
        }
        for operation in FENCED_CANDIDATE_READS {
            assert_eq!(
                error(session.dispatch(
                    operation,
                    &fenced_candidate_arguments(operation, "41"),
                    &initial,
                )),
                "native_operation_pending"
            );
        }
        release.send(()).unwrap();
        let receipt = finish(&mut session).unwrap();
        assert_eq!(receipt.result, "42");
        assert_eq!(receipt.frame, updated);
        assert!(!session.is_uncertain());
        server.join().unwrap();
    });
    endpoint.assert_no_connection();
}

#[test]
fn revoke_before_transport_prevents_a_connection_and_regrant_cannot_revive_the_job() {
    let endpoint = Endpoint::new();
    let initial = frame();
    let (entered, started) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let mut session = NativeSession::with_executor(
        &endpoint.path,
        &initial,
        &grants(),
        move |path, origin, operation, cancel, until| {
            entered.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(2)).unwrap();
            crate::platform::linux_ime_sync::send_native_edit_before(
                path, origin, operation, cancel, until,
            )
        },
    )
    .unwrap();
    session
        .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &initial)
        .unwrap();
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    session.set_grants(&[]).unwrap();
    session.set_grants(&grants()).unwrap();
    assert!(session.is_uncertain());
    assert_eq!(error(session.rebind(&initial)), "native_operation_pending");
    release.send(()).unwrap();
    assert_eq!(error(finish(&mut session)), "native_edit_unconfirmed");
    session.rebind(&initial).unwrap();
    assert!(!session.is_uncertain());
    drop(session);
    endpoint.assert_no_connection();
}

#[test]
fn revocation_or_owner_boundary_after_send_discards_even_a_valid_late_receipt() {
    for boundary in ["revoke", "focus", "private", "context", "disconnect"] {
        let endpoint = Endpoint::new();
        let initial = frame();
        let (sent, observed) = mpsc::sync_channel(1);
        let (release, wait) = mpsc::sync_channel(1);
        let mut session = NativeSession::with_executor(
            &endpoint.path,
            &initial,
            &grants(),
            move |_, origin, _, _, _| {
                sent.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(2)).unwrap();
                let mut receipt = origin.clone();
                receipt.seed.clear();
                receipt.candidates.clear();
                receipt.revision += 1;
                Ok(receipt)
            },
        )
        .unwrap();
        session
            .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &initial)
            .unwrap();
        observed.recv_timeout(Duration::from_secs(2)).unwrap();
        match boundary {
            "revoke" => session.set_grants(&[]).unwrap(),
            "disconnect" => session.cancel(),
            _ => {
                let mut changed = initial.clone();
                match boundary {
                    "focus" => changed.focused = false,
                    "private" => changed.private = true,
                    _ => changed.context += 1,
                }
                assert!(session.observe_frame(&changed).is_err());
            }
        }
        release.send(()).unwrap();
        assert_eq!(error(finish(&mut session)), "native_edit_unconfirmed");
        assert!(session.is_uncertain());
        assert_eq!(
            error(session.dispatch("suzaku.seed.read", &json!({}), &initial)),
            "native_execution_uncertain"
        );
        endpoint.assert_no_connection();
    }
}

#[test]
fn queue_deadline_is_original_and_expired_edits_never_execute() {
    let endpoint = Endpoint::new();
    let initial = frame();
    let executed = Arc::new(AtomicBool::new(false));
    let executed_copy = Arc::clone(&executed);
    let mut session =
        NativeSession::with_executor(&endpoint.path, &initial, &grants(), move |_, _, _, _, _| {
            executed_copy.store(true, Ordering::Release);
            Err("must not execute expired job".into())
        })
        .unwrap();
    assert_eq!(
        error(session.dispatch_before(
            "suzaku.draft.clear",
            &json!({"revision":"41"}),
            &initial,
            Instant::now()
        )),
        "native_edit_unconfirmed"
    );
    assert!(!session.is_pending());
    assert!(session.is_uncertain());
    assert!(!executed.load(Ordering::Acquire));
    endpoint.assert_no_connection();
}

#[test]
fn owner_acceptance_after_the_absolute_deadline_is_not_success_or_no_execution() {
    let endpoint = Endpoint::new();
    let initial = frame();
    let (entered, started) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let mut session = NativeSession::with_executor(
        &endpoint.path,
        &initial,
        &grants(),
        move |_, origin, _, _, _| {
            entered.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(2)).unwrap();
            let mut receipt = origin.clone();
            receipt.seed.clear();
            receipt.candidates.clear();
            receipt.revision += 1;
            Ok(receipt)
        },
    )
    .unwrap();
    session
        .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &initial)
        .unwrap();
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    // Deterministically expire the owner barrier, without a timing-sensitive
    // sleep or increasing the real deadline to accommodate a slow fixture.
    session.pending.as_mut().unwrap().until = Instant::now();
    assert_eq!(error(session.poll()), "native_edit_unconfirmed");
    assert!(
        session.is_pending(),
        "still drain the worker before recovery"
    );
    release.send(()).unwrap();
    assert_eq!(error(finish(&mut session)), "native_edit_unconfirmed");
    assert!(session.is_uncertain());
}

#[test]
fn legacy_boolean_ack_and_disconnected_hosts_fail_closed_without_fallback_or_retry() {
    for response in [b"1".as_slice(), b"0".as_slice(), b"".as_slice()] {
        let endpoint = Endpoint::new();
        let initial = frame();
        let mut session = NativeSession::new_at(&endpoint.path, &initial, &grants()).unwrap();
        std::thread::scope(|scope| {
            let server = scope.spawn(|| {
                let mut peer = endpoint.accept();
                let mut request = String::new();
                peer.read_to_string(&mut request).unwrap();
                assert_eq!(request, format!("J{} 12 41 X", initial.host));
                peer.write_all(response).unwrap();
            });
            session
                .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &initial)
                .unwrap();
            assert_eq!(error(finish(&mut session)), "native_edit_unconfirmed");
            server.join().unwrap();
        });
        assert!(session.is_uncertain());
        endpoint.assert_no_connection();
    }
}

#[test]
fn drop_cancels_an_active_lease_and_joins_its_only_worker() {
    let endpoint = Endpoint::new();
    let initial = frame();
    let (entered, started) = mpsc::sync_channel(1);
    let finished = Arc::new(AtomicBool::new(false));
    let finished_copy = Arc::clone(&finished);
    let mut session = NativeSession::with_executor(
        &endpoint.path,
        &initial,
        &grants(),
        move |_, _, _, cancel, _| {
            entered.send(()).unwrap();
            let bound = Instant::now() + Duration::from_secs(2);
            while !cancel.load(Ordering::Acquire) {
                assert!(
                    Instant::now() < bound,
                    "Drop must cancel the execution lease"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
            finished_copy.store(true, Ordering::Release);
            Err("synthetic cancelled transport".into())
        },
    )
    .unwrap();
    session
        .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &initial)
        .unwrap();
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    drop(session);
    assert!(finished.load(Ordering::Acquire));
    endpoint.assert_no_connection();
}

#[test]
fn completion_tickets_cannot_clear_another_pending_edit() {
    let endpoint = Endpoint::new();
    let initial = frame();
    let (entered, started) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let mut session = NativeSession::with_executor(
        &endpoint.path,
        &initial,
        &grants(),
        move |_, origin, _, _, _| {
            entered.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(2)).unwrap();
            let mut receipt = origin.clone();
            receipt.seed.clear();
            receipt.candidates.clear();
            receipt.revision += 1;
            Ok(receipt)
        },
    )
    .unwrap();
    session
        .dispatch("suzaku.draft.clear", &json!({"revision":"41"}), &initial)
        .unwrap();
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    session.pending.as_mut().unwrap().ticket += 1;
    release.send(()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match session.poll() {
            Err("native_completion_mismatch") => break,
            Ok(None) => {}
            _ => panic!("mismatched ticket cannot publish success"),
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(session.is_pending());
    assert!(session.is_uncertain());
    assert_eq!(error(session.rebind(&initial)), "native_operation_pending");
}
