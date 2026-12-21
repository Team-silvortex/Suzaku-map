//! Fixed synthetic protocol scenarios; no model, network or desktop input is used.
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use suzaku_map::ime::candidate_mix::{CandidateKind, CandidateSource};
use suzaku_map::ime::{
    CommitOptions, EngineConfig, PredictionStatus, SpellingEdit, XRTabletImeEngine,
};
use suzaku_map::prediction::{
    PROTOCOL_VERSION, PredictionCancellation, PredictionCandidate, PredictionError,
    PredictionInput, PredictionKind, PredictionOutput, PredictionProvider, PredictionRequest,
    PredictionResponse, PredictionWait,
};

fn input(language: &str, seed: &str, conversion: &str, context: &str) -> PredictionInput {
    PredictionInput {
        language_id: language.into(),
        seed_text: seed.into(),
        normalized_phrase: conversion.into(),
        context_before_cursor: context.into(),
        confidence: 0.85,
        degraded: false,
    }
}

fn candidate(text: &str, kind: Option<PredictionKind>) -> PredictionCandidate {
    PredictionCandidate {
        text: text.into(),
        score_bias: 1.0,
        kind,
    }
}

#[test]
fn wire_roundtrips_exact_multilingual_drafts_without_provider_or_ui_fields() {
    for (language, seed, conversion, context) in [
        ("en", "  please  sen ", "  please  sen ", "First draft. "),
        ("zh-Hans", "中文，zhong w\u{3000}", "中文，中文", "你好。"),
        ("ja", "日本語\u{a0}nyu ", "日本語\u{a0}入力", "こんにちは。"),
    ] {
        let request = PredictionRequest::new(42, input(language, seed, conversion, context));
        assert_eq!(request.version, PROTOCOL_VERSION);
        assert_eq!(request.output, PredictionOutput::CompleteDraftReplacement);
        request.validate().unwrap();
        let wire = serde_json::to_value(&request).unwrap();
        let names: BTreeSet<_> = wire
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            names,
            BTreeSet::from(["version", "request_id", "input", "output", "limits"])
        );
        let input_names: BTreeSet<_> = wire["input"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            input_names,
            BTreeSet::from([
                "language_id",
                "seed_text",
                "normalized_phrase",
                "context_before_cursor",
                "confidence",
                "degraded",
            ])
        );
        let decoded: PredictionRequest = serde_json::from_value(wire).unwrap();
        assert_eq!(decoded, request);
        assert_eq!(decoded.input.seed_text, seed);
        assert_eq!(decoded.input.normalized_phrase, conversion);
        assert_eq!(decoded.input.context_before_cursor, context);

        let response = PredictionResponse::new(
            &request,
            vec![
                candidate(&format!("{seed}Word"), Some(PredictionKind::Word)),
                candidate(&format!("{conversion}。"), Some(PredictionKind::Sentence)),
                candidate(&format!("{seed}😀"), None),
            ],
        );
        response.validate_for(&request).unwrap();
        let response_wire = serde_json::to_value(&response).unwrap();
        let decoded: PredictionResponse = serde_json::from_value(response_wire).unwrap();
        assert_eq!(decoded, response);
        decoded.validate_for(&request).unwrap();
    }
}

#[test]
fn request_limits_count_unicode_scalars_and_reject_unbounded_inputs() {
    let request = PredictionRequest::new(
        7,
        input(
            "zh-Hans",
            &"字".repeat(256),
            &"字".repeat(416),
            &"😀".repeat(160),
        ),
    );
    request.validate().unwrap();
    for field in 0..3 {
        let mut invalid = request.clone();
        match field {
            0 => invalid.input.seed_text.push('字'),
            1 => invalid.input.normalized_phrase.push('字'),
            _ => invalid.input.context_before_cursor.push('😀'),
        }
        assert!(invalid.validate().is_err(), "oversized field {field}");
    }
    for max_candidates in [0, 7, usize::MAX] {
        let mut invalid = request.clone();
        invalid.limits.max_candidates = max_candidates;
        assert!(invalid.validate().is_err());
    }
    for max_generated_chars in [0, 161, usize::MAX] {
        let mut invalid = request.clone();
        invalid.limits.max_generated_chars = max_generated_chars;
        assert!(invalid.validate().is_err());
    }
    for confidence in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut invalid = request.clone();
        invalid.input.confidence = confidence;
        assert!(invalid.validate().is_err());
    }
}

#[test]
fn response_identity_and_version_are_checked_before_candidates_are_accepted() {
    let request = PredictionRequest::new(100, input("en", "hel", "hel", ""));
    let response = PredictionResponse::new(
        &request,
        vec![candidate("hello", Some(PredictionKind::Word))],
    );
    response.validate_for(&request).unwrap();

    let mut wrong_request = request.clone();
    wrong_request.version = PROTOCOL_VERSION + 1;
    assert!(wrong_request.validate().is_err());
    assert!(response.validate_for(&wrong_request).is_err());

    let mut wrong_response = response.clone();
    wrong_response.version = PROTOCOL_VERSION + 1;
    assert!(wrong_response.validate_for(&request).is_err());
    wrong_response = response.clone();
    wrong_response.request_id += 1;
    assert!(wrong_response.validate_for(&request).is_err());
}

#[test]
fn wire_rejects_unknown_output_actions_and_nonprediction_candidate_kinds() {
    let request = PredictionRequest::new(3, input("en", "hel", "hel", ""));
    let request_wire = serde_json::to_value(&request).unwrap();
    for action in ["append_token", "commit_text", "unknown"] {
        let mut wire = request_wire.clone();
        wire["output"] = serde_json::json!(action);
        assert!(
            serde_json::from_value::<PredictionRequest>(wire).is_err(),
            "unsupported output action {action} must not become a replacement"
        );
    }
    let response = PredictionResponse::new(&request, vec![candidate("hello", None)]);
    let response_wire = serde_json::to_value(&response).unwrap();
    serde_json::from_value::<PredictionResponse>(response_wire.clone())
        .unwrap()
        .validate_for(&request)
        .unwrap();
    for kind in ["literal", "unknown", "tool_call"] {
        let mut wire = response_wire.clone();
        wire["candidates"][0]["kind"] = serde_json::json!(kind);
        assert!(
            serde_json::from_value::<PredictionResponse>(wire).is_err(),
            "unsupported candidate kind {kind} must not cross the protocol boundary"
        );
    }
}

#[test]
fn response_rejects_unsafe_nonfinite_and_oversized_candidate_batches() {
    let request = PredictionRequest::new(1, input("en", "hel", "hel", ""));
    for text in ["", "   ", "hel\0lo", "hello\nworld", "hello\u{7f}"] {
        let response = PredictionResponse::new(&request, vec![candidate(text, None)]);
        assert!(response.validate_for(&request).is_err(), "{text:?}");
    }
    for score_bias in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut item = candidate("hello", None);
        item.score_bias = score_bias;
        assert!(
            PredictionResponse::new(&request, vec![item])
                .validate_for(&request)
                .is_err()
        );
    }
    let too_many = vec![candidate("hello", None); request.limits.max_candidates + 1];
    assert!(
        PredictionResponse::new(&request, too_many)
            .validate_for(&request)
            .is_err()
    );
    assert!(
        PredictionResponse::new(&request, vec![candidate(&"新".repeat(417), None)])
            .validate_for(&request)
            .is_err()
    );
}

#[test]
fn complete_replacements_charge_the_generated_suffix_not_the_typed_prefix() {
    let prefix = "字".repeat(256);
    let request = PredictionRequest::new(19, input("zh-Hans", &prefix, &prefix, ""));
    let full = format!("{prefix}{}", "新".repeat(160));
    PredictionResponse::new(
        &request,
        vec![candidate(&full, Some(PredictionKind::Sentence))],
    )
    .validate_for(&request)
    .unwrap();
    assert!(
        PredictionResponse::new(&request, vec![candidate(&format!("{full}新"), None)])
            .validate_for(&request)
            .is_err()
    );
    let mut small = PredictionRequest::new(20, input("en", "hel", "hel", ""));
    small.limits.max_candidates = 1;
    small.limits.max_generated_chars = 2;
    PredictionResponse::new(&small, vec![candidate("hello", Some(PredictionKind::Word))])
        .validate_for(&small)
        .unwrap();
    assert!(
        PredictionResponse::new(&small, vec![candidate("hellos", None)])
            .validate_for(&small)
            .is_err()
    );
}

#[test]
fn cancellation_is_shared_by_clones_and_isolated_between_requests() {
    let cancellation = PredictionCancellation::default();
    let observer = cancellation.clone();
    let other = PredictionCancellation::default();
    cancellation.check().unwrap();
    assert!(!observer.is_cancelled());
    cancellation.cancel();
    assert!(observer.is_cancelled());
    assert_eq!(observer.check(), Err(PredictionError::Cancelled));
    other.check().unwrap();
}

type Reply = Result<PredictionResponse, PredictionError>;
type ObservedRequest = (PredictionRequest, PredictionCancellation);

struct ControlledProvider {
    requests: mpsc::Sender<ObservedRequest>,
    replies: Mutex<mpsc::Receiver<Reply>>,
}

impl PredictionProvider for ControlledProvider {
    fn predict(&self, request: &PredictionRequest, cancellation: &PredictionCancellation) -> Reply {
        self.requests
            .send((request.clone(), cancellation.clone()))
            .unwrap();
        // Deliberately allow a late response after cancellation: the engine must
        // defend its own revision even if an external provider ignores the flag.
        self.replies
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap_or(Err(PredictionError::Timeout))
    }
}

fn controlled(
    language: &str,
) -> (
    XRTabletImeEngine,
    mpsc::Receiver<ObservedRequest>,
    mpsc::Sender<Reply>,
) {
    controlled_with_mix(language, true)
}

fn controlled_with_mix(
    language: &str,
    ibus_mix: bool,
) -> (
    XRTabletImeEngine,
    mpsc::Receiver<ObservedRequest>,
    mpsc::Sender<Reply>,
) {
    controlled_output(language, ibus_mix, PredictionOutput::default())
}

fn controlled_output(
    language: &str,
    ibus_mix: bool,
    output: PredictionOutput,
) -> (
    XRTabletImeEngine,
    mpsc::Receiver<ObservedRequest>,
    mpsc::Sender<Reply>,
) {
    let (requests_tx, requests) = mpsc::channel();
    let (replies, replies_rx) = mpsc::channel();
    let mut engine = XRTabletImeEngine::new(EngineConfig {
        default_language: language.into(),
        ..Default::default()
    });
    if ibus_mix {
        engine.enable_ibus_candidate_mix();
    }
    let provider = Arc::new(ControlledProvider {
        requests: requests_tx,
        replies: Mutex::new(replies_rx),
    });
    if output == PredictionOutput::default() {
        engine.configure_prediction_provider(Some(provider));
    } else {
        engine.configure_prediction_provider_with_output(Some(provider), output);
    }
    (engine, requests, replies)
}

fn receive(requests: &mpsc::Receiver<ObservedRequest>) -> ObservedRequest {
    requests.recv_timeout(Duration::from_secs(2)).unwrap()
}

fn settle(engine: &mut XRTabletImeEngine) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while engine.prediction_pending() && Instant::now() < deadline {
        engine.poll_prediction();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!engine.prediction_pending(), "prediction did not settle");
}

fn answer_sentence(
    engine: &mut XRTabletImeEngine,
    requests: &mpsc::Receiver<ObservedRequest>,
    replies: &mpsc::Sender<Reply>,
    seed: &str,
    sentence: &str,
) -> usize {
    engine.seed(seed);
    let (request, _) = receive(requests);
    assert_eq!(request.input.seed_text, seed);
    replies
        .send(Ok(PredictionResponse::new(
            &request,
            vec![candidate(sentence, Some(PredictionKind::Sentence))],
        )))
        .unwrap();
    settle(engine);
    engine
        .candidates()
        .iter()
        .position(|row| row.source == CandidateSource::Model && row.text == sentence)
        .expect("the fixture needs a distinct model sentence")
}

#[test]
fn a_chosen_sentence_is_the_exact_next_request_and_enter_payload() {
    for (language, seed, chosen, continuation) in [
        (
            "ja",
            "ashitanokaigi",
            "明日の会議について、詳細を確認したいと思います。",
            "よろしくお願いします。",
        ),
        (
            "zh-Hans",
            "mingtiankaihui",
            "明天开会先确认 API",
            " 的调用方式。",
        ),
    ] {
        for mixed in [false, true] {
            let (mut engine, requests, replies) =
                controlled_output(language, mixed, PredictionOutput::SentenceContinuation);
            let index = answer_sentence(&mut engine, &requests, &replies, seed, chosen);
            engine.select_candidate_in_place(index);
            engine.edit_seed(chosen, SpellingEdit::Adopt);
            let (next, _) = receive(&requests);
            assert_eq!(next.input.seed_text, chosen);
            assert_eq!(next.input.normalized_phrase, chosen);
            assert!(next.input.context_before_cursor.is_empty());
            assert_eq!(engine.snapshot().draft_text, chosen);
            let longer = format!("{chosen}{continuation}");
            replies
                .send(Ok(PredictionResponse::new(
                    &next,
                    vec![candidate(&longer, Some(PredictionKind::Sentence))],
                )))
                .unwrap();
            settle(&mut engine);
            assert!(engine.candidates().iter().any(|row| row.text == longer));
            assert_eq!(engine.snapshot().draft_text, chosen);
            assert!(engine.snapshot().committed_text.is_empty());
            let committed = engine.commit(CommitOptions { force: true });
            assert_eq!(committed.text.as_deref(), Some(chosen));
            assert_eq!(committed.snapshot.committed_text, chosen);
            assert!(!engine.commit(CommitOptions { force: true }).ok);
        }
    }
}

#[test]
fn standard_predictions_can_convert_only_the_unadopted_reading() {
    for mixed in [false, true] {
        let (mut engine, requests, replies) = controlled_with_mix("ja", mixed);
        engine.edit_seed("確認したい", SpellingEdit::Adopt);
        engine.replace_seed("確認したいkanji");
        let (request, _) = receive(&requests);
        assert_eq!(request.input.normalized_phrase, "確認したい漢字");
        replies
            .send(Ok(PredictionResponse::new(
                &request,
                vec![
                    candidate("確認下い漢字です。", None),
                    candidate("確認したい漢字を選びます。", None),
                ],
            )))
            .unwrap();
        settle(&mut engine);
        assert!(
            engine
                .candidates()
                .iter()
                .all(|row| row.text.starts_with("確認したい"))
        );
        assert!(
            engine
                .candidates()
                .iter()
                .any(|row| row.text == "確認したい漢字を選びます。")
        );
        assert_eq!(engine.snapshot().draft_text, "確認したい漢字");
    }
}

#[test]
fn undo_restores_the_already_ranked_page_and_retires_the_next_drafts_reply() {
    for (language, seed, sentence) in [
        (
            "en",
            "  Preview  only ",
            "  Preview  only the final paragraph.",
        ),
        ("zh-Hans", "乾，元亨", "乾，元亨，利贞。"),
        ("ja", "この文だけ", "この文だけ確認してください。"),
    ] {
        for mixed in [false, true] {
            let (mut engine, requests, replies) =
                controlled_output(language, mixed, PredictionOutput::SentenceContinuation);
            let index = answer_sentence(&mut engine, &requests, &replies, seed, sentence);
            let first_page = engine.candidates().to_vec();
            engine.select_candidate(index);
            engine.stage_selected_preference();
            engine.edit_seed(sentence, SpellingEdit::Adopt);
            let (adopted, flag) = receive(&requests);
            assert_eq!(adopted.input.seed_text, sentence);
            engine.edit_seed(seed, SpellingEdit::UndoAdoption);
            assert!(flag.is_cancelled());
            assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
            assert_eq!(engine.candidates(), first_page);
            assert_eq!(engine.selected_index(), 0);
            assert_eq!(engine.selected_completion_text(true), None);
            assert_eq!(engine.marked_text(), seed);
            assert_eq!(engine.preference_count(), 0);
            assert!(engine.snapshot().committed_text.is_empty());
            replies
                .send(Ok(PredictionResponse::new(
                    &adopted,
                    vec![candidate(
                        &format!("{sentence} More."),
                        Some(PredictionKind::Sentence),
                    )],
                )))
                .unwrap();
            // The same worker must drain that stale reply before it could
            // dispatch another request. Keep the old page ready past debounce.
            assert_eq!(
                requests
                    .recv_timeout(Duration::from_millis(490))
                    .unwrap_err(),
                mpsc::RecvTimeoutError::Timeout
            );
            assert!(!engine.poll_prediction());
            assert_eq!(engine.candidates(), first_page);
            assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
            engine.select_candidate(index);
            assert_eq!(
                engine.commit(CommitOptions { force: true }).text.as_deref(),
                Some(sentence)
            );
        }
    }
}

#[test]
fn undo_also_reuses_a_settled_local_only_page_without_labeling_it_as_ai() {
    for corroborated in [true, false] {
        let (mut engine, requests, replies) = controlled("en");
        engine.seed("hel");
        let (request, _) = receive(&requests);
        let reply = if corroborated {
            Ok(PredictionResponse::new(
                &request,
                vec![candidate("hello", Some(PredictionKind::Word))],
            ))
        } else {
            Err(PredictionError::NoCandidates)
        };
        replies.send(reply).unwrap();
        settle(&mut engine);
        let ranked = engine.candidates().to_vec();
        let status = engine.prediction_status();
        let error = engine.prediction_error().cloned();
        assert_eq!(
            status,
            if corroborated {
                PredictionStatus::Ready
            } else {
                PredictionStatus::Unavailable
            }
        );
        assert!(
            ranked
                .iter()
                .all(|row| row.source == CandidateSource::Local)
        );
        let index = ranked.iter().position(|row| row.text == "hello").unwrap();
        engine.select_candidate(index);
        engine.edit_seed("hello", SpellingEdit::Adopt);
        engine.edit_seed("hel", SpellingEdit::UndoAdoption);
        assert_eq!(engine.prediction_status(), status);
        assert_eq!(engine.prediction_error(), error.as_ref());
        assert_eq!(engine.candidates(), ranked);
        assert_eq!(engine.selected_index(), 0);
        assert!(requests.try_recv().is_err());
    }
}

#[test]
fn retyping_or_crossing_an_input_boundary_cannot_recover_a_retired_model_page() {
    const SEED: &str = "hello ";
    const ROW: &str = "hello from this draft.";
    for boundary in [
        "typing",
        "new field",
        "edit",
        "mode",
        "provider",
        "clear",
        "language",
        "disable",
        "commit",
        "cancel",
        "wrong text",
        "second undo",
    ] {
        let (mut engine, requests, replies) = controlled_with_mix("en", true);
        let index = answer_sentence(&mut engine, &requests, &replies, SEED, ROW);
        engine.select_candidate(index);
        engine.edit_seed(ROW, SpellingEdit::Adopt);
        match boundary {
            "new field" => engine.clear_session_context(),
            "edit" => {
                engine.replace_seed("hello from this draf");
                engine.replace_seed(ROW);
            }
            "mode" => engine.set_prediction_output(PredictionOutput::SentenceContinuation),
            "provider" => engine.configure_prediction_provider(None),
            "clear" => engine.clear_preferences(),
            "language" => {
                engine.set_language("zh-Hans");
                engine.set_language("en");
            }
            "disable" => engine.set_preferences_enabled(false),
            "commit" => assert!(engine.commit(CommitOptions { force: true }).ok),
            "cancel" => engine.cancel_prediction(),
            "second undo" => {
                engine.edit_seed(SEED, SpellingEdit::UndoAdoption);
                assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
            }
            _ => {}
        }
        let old = if boundary == "wrong text" {
            "hello"
        } else {
            SEED
        };
        if boundary == "typing" {
            engine.replace_seed(old);
        } else {
            engine.edit_seed(old, SpellingEdit::UndoAdoption);
        }
        assert_eq!(engine.marked_text(), old);
        assert_ne!(
            engine.prediction_status(),
            PredictionStatus::Ready,
            "{boundary}"
        );
        assert!(
            engine
                .candidates()
                .iter()
                .all(|row| row.source == CandidateSource::Local),
            "{boundary}"
        );
        engine.cancel_prediction();
    }
}

#[test]
fn timed_out_provider_keeps_its_slot_but_loses_the_draft_and_queue() {
    let (entered, requests) = mpsc::channel();
    let (replies, rx) = mpsc::channel();
    let mut engine = XRTabletImeEngine::new(EngineConfig::default());
    engine.enable_candidate_mix();
    engine.configure_input_prediction_with_wait(
        None,
        None,
        Some(Arc::new(ControlledProvider {
            requests: entered,
            replies: Mutex::new(rx),
        })),
        PredictionOutput::SentenceContinuation,
        PredictionWait::Fixed(250),
    );
    // The 400 ms settling pause must not consume the 250 ms wait.
    let seed = "please preview ";
    engine.seed(seed);
    let local = engine.candidates().to_vec();
    let (old, cancelled) = receive(&requests);
    assert_eq!(old.input.seed_text, seed);
    // No reply. Polling must still end this wait without joining the worker.
    settle(&mut engine);
    assert!(cancelled.is_cancelled());
    assert_eq!(engine.prediction_error(), Some(&PredictionError::Timeout));
    assert_eq!(engine.candidates(), local);
    assert_eq!(engine.snapshot().seed_text, seed);
    assert!(engine.snapshot().committed_text.is_empty());
    assert!(!engine.poll_prediction());

    // The first provider intentionally ignores cancellation. One subsequent
    // draft ages out in the queue without a second worker or a new API call.
    engine.set_prediction_output(PredictionOutput::CompleteDraftReplacement);
    engine.seed("superseded");
    let queued = engine.candidates().to_vec();
    settle(&mut engine);
    assert_eq!(engine.prediction_error(), Some(&PredictionError::Timeout));
    assert_eq!(engine.candidates(), queued);
    assert!(requests.try_recv().is_err());
    engine.seed("hel");
    replies
        .send(Ok(PredictionResponse::new(
            &old,
            vec![candidate("please preview the obsolete file.", None)],
        )))
        .unwrap();
    let (fresh, live) = receive(&requests);
    assert_eq!(fresh.input.seed_text, "hel");
    assert!(!live.is_cancelled());
    assert!(engine.prediction_error().is_none());
    replies
        .send(Ok(PredictionResponse::new(
            &fresh,
            vec![candidate(
                "hello from the current draft.",
                Some(PredictionKind::Sentence),
            )],
        )))
        .unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
    assert!(
        engine
            .candidates()
            .iter()
            .any(|row| row.text == "hello from the current draft.")
    );
    assert!(
        !engine
            .candidates()
            .iter()
            .any(|row| row.text.contains("obsolete"))
    );
    assert!(engine.snapshot().committed_text.is_empty());
    assert!(requests.try_recv().is_err());
}

#[test]
fn rebinding_never_accepts_a_previous_providers_response_for_the_same_draft() {
    for disable_first in [false, true] {
        let mut engine = XRTabletImeEngine::new(EngineConfig::default());
        engine.enable_ibus_candidate_mix();
        engine.replace_seed("hel");
        let (entered, requests) = mpsc::channel();
        let (replies, rx) = mpsc::channel();
        engine.configure_prediction_provider(Some(Arc::new(ControlledProvider {
            requests: entered,
            replies: Mutex::new(rx),
        })));
        let (old, _) = receive(&requests);
        let old_response = PredictionResponse::new(
            &old,
            vec![candidate(
                "hello from the previous provider.",
                Some(PredictionKind::Sentence),
            )],
        );
        replies.send(Err(PredictionError::Timeout)).unwrap();
        settle(&mut engine);
        if disable_first {
            engine.configure_prediction_provider(None);
        }
        let (entered, current) = mpsc::channel();
        let (reply, rx) = mpsc::channel();
        engine.configure_prediction_provider(Some(Arc::new(ControlledProvider {
            requests: entered,
            replies: Mutex::new(rx),
        })));
        let local = engine.candidates().to_vec();
        let (fresh, _) = receive(&current);
        assert_eq!(fresh.input, old.input);
        reply.send(Ok(old_response)).unwrap();
        settle(&mut engine);
        assert_eq!(
            engine.prediction_error(),
            Some(&PredictionError::InvalidResponse),
            "old ID {}, new ID {}",
            old.request_id,
            fresh.request_id
        );
        assert_ne!(fresh.request_id, old.request_id);
        assert_eq!(engine.candidates(), local);
        assert_eq!(engine.marked_text(), "hel");
    }
}

#[test]
fn rebinding_waits_for_an_uncancellable_call_and_keeps_only_the_latest_draft() {
    let (mut engine, first, release) = controlled("en");
    engine.replace_seed("hel");
    let (old, cancel) = receive(&first);
    let (entered, intermediate) = mpsc::channel();
    let (_reply, rx) = mpsc::channel();
    engine.configure_prediction_provider(Some(Arc::new(ControlledProvider {
        requests: entered,
        replies: Mutex::new(rx),
    })));
    assert!(cancel.is_cancelled());
    assert!(
        matches!(
            intermediate.recv_timeout(Duration::from_millis(250)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ),
        "a second provider started before the first returned"
    );
    engine.configure_prediction_provider(None);
    assert_eq!(engine.prediction_status(), PredictionStatus::Disabled);
    assert!(
        matches!(
            intermediate.recv_timeout(Duration::from_secs(1)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ),
        "the replaced provider is still retained"
    );

    let (entered, current) = mpsc::channel();
    let (reply, rx) = mpsc::channel();
    engine.configure_prediction_provider(Some(Arc::new(ControlledProvider {
        requests: entered,
        replies: Mutex::new(rx),
    })));
    for seed in ["he", "ple", "please ", "hel", "hello "] {
        engine.replace_seed(seed);
        assert_eq!(engine.candidates()[0].text, seed);
    }
    assert!(
        matches!(
            current.recv_timeout(Duration::from_millis(250)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ),
        "disable and re-enable bypassed the old call"
    );
    let local = engine.snapshot();
    release.send(Err(PredictionError::Timeout)).unwrap();
    let (fresh, token) = receive(&current);
    assert!(!token.is_cancelled());
    assert_ne!(fresh.request_id, old.request_id);
    assert_eq!(fresh.input.seed_text, "hello ");
    assert!(!engine.poll_prediction());
    assert_eq!(engine.snapshot(), local);
    assert_eq!(engine.prediction_status(), PredictionStatus::Pending);
    let text = "hello from the current provider.";
    reply
        .send(Ok(PredictionResponse::new(
            &fresh,
            vec![candidate(text, Some(PredictionKind::Sentence))],
        )))
        .unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
    assert!(engine.candidates().iter().any(|row| row.text == text));
    assert!(current.try_recv().is_err());
}

#[test]
fn a_stop_mark_alone_does_not_complete_a_sentence_or_replace_local_choices() {
    for (language, seed, prefix, tail) in [
        (
            "en",
            "Please don't publish this until ",
            "Please don't publish this until ",
            "…",
        ),
        ("zh-Hans", "mingtiankaihui", "明天开会", "。"),
        ("ja", "ashitanokaigi", "明日の会議", "　？！"),
    ] {
        for mixed in [false, true] {
            let (mut engine, requests, replies) =
                controlled_output(language, mixed, PredictionOutput::SentenceContinuation);
            engine.seed(seed);
            let local = engine.candidates().to_vec();
            let (request, _) = receive(&requests);
            assert_eq!(request.input.normalized_phrase, prefix);
            replies
                .send(Ok(PredictionResponse::new(
                    &request,
                    vec![candidate(
                        &format!("{prefix}{tail}"),
                        Some(PredictionKind::Sentence),
                    )],
                )))
                .unwrap();
            settle(&mut engine);
            assert_eq!(
                engine.prediction_status(),
                PredictionStatus::Unavailable,
                "{language} mixed={mixed}"
            );
            assert_eq!(
                engine.prediction_error(),
                Some(&PredictionError::NoCandidates)
            );
            assert_eq!(engine.candidates(), local);
            assert_eq!(engine.snapshot().seed_text, seed);
            assert!(engine.snapshot().committed_text.is_empty());
            assert!(requests.try_recv().is_err());
        }
    }
}

#[test]
fn continuation_reaches_both_candidate_lists_as_an_editable_full_draft() {
    for (language, seed, rejected, sentence) in [
        (
            "en",
            "  Preview  only ",
            "  Modify  only this project.",
            "  Preview  only the changes in this project and wait for my confirmation.",
        ),
        ("zh-Hans", "乾，元亨", "坤，元亨。", "乾，元亨，利贞。"),
        (
            "ja",
            "この文だけ",
            "全文を変更します。",
            "この文だけ確認してください。",
        ),
    ] {
        for mixed in [false, true] {
            let (mut engine, requests, replies) =
                controlled_output(language, mixed, PredictionOutput::SentenceContinuation);
            engine.seed(seed);
            let local = engine.candidates().to_vec();
            assert!(local.iter().any(|row| row.text == seed));
            let (request, _) = receive(&requests);
            assert_eq!(engine.candidates(), local);
            assert_eq!(request.input.seed_text, seed);
            let wire = serde_json::to_value(&request).unwrap();
            assert_eq!(wire["output"], "sentence_continuation");
            assert_eq!(
                serde_json::from_value::<PredictionRequest>(wire).unwrap(),
                request
            );
            let kind = Some(PredictionKind::Sentence);
            // A provider that ignored the task cannot use up the panel's three
            // available model slots with rewrites or duplicates of the draft.
            replies
                .send(Ok(PredictionResponse::new(
                    &request,
                    vec![
                        candidate(rejected, kind),
                        candidate(seed, kind),
                        candidate(&format!("{seed}  "), kind),
                        candidate(&format!("{seed}…"), kind),
                        candidate(sentence, kind),
                    ],
                )))
                .unwrap();
            settle(&mut engine);
            assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
            assert_eq!(engine.snapshot().seed_text, seed);
            assert!(engine.snapshot().committed_text.is_empty());
            assert_eq!(engine.candidates()[0], local[0]);
            assert!(!engine.candidates().iter().any(|row| row.text == rejected));
            assert!(
                !engine
                    .candidates()
                    .iter()
                    .any(|row| row.text == format!("{seed}…"))
            );
            let index = engine
                .candidates()
                .iter()
                .position(|row| row.source == CandidateSource::Model && row.text == sentence)
                .expect("full sentence candidate");
            engine.select_candidate(index);
            assert!(engine.snapshot().committed_text.is_empty());
            assert_eq!(
                engine.commit(CommitOptions { force: true }).text.as_deref(),
                Some(sentence)
            );
            assert!(requests.try_recv().is_err());
        }
    }
}

#[test]
fn long_deep_english_keeps_both_full_replies_ahead_of_their_extracted_words() {
    let seed = "The figures in the last two columns still disagree.  Please don't send the report to the client until we've had a chance to ";
    let sentences = [
        "reconcile the discrepancies.",
        "check the figures and resolve the mismatch.",
    ];
    for mixed in [true, false] {
        let (mut engine, requests, replies) =
            controlled_output("en", mixed, PredictionOutput::SentenceContinuation);
        engine.seed(seed);
        let anchors = engine.candidates()[..2].to_vec();
        let (request, _) = receive(&requests);
        let choices = sentences.map(|ending| format!("{seed}{ending}"));
        replies
            .send(Ok(PredictionResponse::new(
                &request,
                choices.iter().map(|s| candidate(s, None)).collect(),
            )))
            .unwrap();
        settle(&mut engine);
        let ranked = engine.candidates();
        assert_eq!(ranked[..2], anchors);
        for (slot, text) in choices.iter().enumerate() {
            let index = slot + 2;
            let card = &ranked[index];
            assert_eq!(&card.text, text);
            assert_eq!(card.source, CandidateSource::Model);
            assert_eq!(card.label, format!("…{} · AI", sentences[slot]));
            assert!(
                engine
                    .ibus_candidate_label(index)
                    .unwrap()
                    .contains(sentences[slot].split_whitespace().next().unwrap())
            );
        }
        if mixed {
            for word in ["reconcile", "check"] {
                assert!(
                    ranked[4..6]
                        .iter()
                        .any(|row| row.text == format!("{seed}{word}")
                            && row.kind == CandidateKind::Word)
                );
            }
        }
        engine.select_candidate_in_place(3);
        assert_eq!(
            engine.commit(CommitOptions { force: true }).text.as_ref(),
            Some(&choices[1])
        );
        assert!(requests.try_recv().is_err());
    }
}

#[test]
fn deep_reading_boundary_does_not_change_standard_or_reuse_an_old_draft() {
    let head = "请先不要把这份报告";
    let seed = format!("{head}fagei");
    let (mut engine, requests, replies) = controlled("zh-Hans");
    engine.seed(&seed);
    let local = engine.candidates().to_vec();
    assert_eq!(local[0].text, format!("{head}发给你了"));
    let (standard, _) = receive(&requests);
    assert_eq!(standard.input.normalized_phrase, local[0].text);
    replies.send(Err(PredictionError::NoCandidates)).unwrap();
    settle(&mut engine);

    let (mut deep, requests, replies) =
        controlled_output("zh-Hans", true, PredictionOutput::SentenceContinuation);
    deep.seed(&seed);
    let (old, cancelled) = receive(&requests);
    assert_eq!(old.input.normalized_phrase, format!("{head}发给"));
    deep.seed(format!("{head}fage"));
    deep.seed(&seed);
    assert!(cancelled.is_cancelled());
    replies
        .send(Ok(PredictionResponse::new(
            &old,
            vec![candidate(&format!("{head}发给已失效的收件人。"), None)],
        )))
        .unwrap();
    let (current, _) = receive(&requests);
    assert_ne!(old.request_id, current.request_id);
    assert_eq!(old.input, current.input);
    assert!(!deep.poll_prediction());
    assert_eq!(deep.candidates(), local);
    replies.send(Err(PredictionError::Timeout)).unwrap();
    settle(&mut deep);
    assert_eq!(deep.marked_text(), seed);
    assert_eq!(deep.candidates(), local);
}

#[test]
fn long_deep_cjk_previews_distinguish_the_new_words_and_preserve_exact_delivery() {
    for (lang, head, reading, conversion, endings) in [
        (
            "ja",
            "資料の内容はまだ確認中ですので、関係者全員の確認が終わるまでは、このファイルを社外に",
            "kyouyuu",
            "共有",
            ["しないでください。", "することはお控えください。"],
        ),
        (
            "zh-Hans",
            "为了防止大家用错版本，我们还在核对报告里最后两列的数据。在确认数字完全一致之前，请先不要把这份报告",
            "fagei",
            "发给",
            ["其他人。", "客户，以免造成误解。"],
        ),
    ] {
        for mixed in [true, false] {
            let seed = format!("{head}{reading}");
            let prefix = format!("{head}{conversion}");
            let (mut engine, requests, replies) =
                controlled_output(lang, mixed, PredictionOutput::SentenceContinuation);
            engine.seed(&seed);
            let anchor = engine.candidates()[0].clone();
            let (request, _) = receive(&requests);
            assert_eq!(request.input.normalized_phrase, prefix);
            let choices = endings.map(|tail| format!("{prefix}{tail}"));
            replies
                .send(Ok(PredictionResponse::new(
                    &request,
                    choices.iter().map(|s| candidate(s, None)).collect(),
                )))
                .unwrap();
            settle(&mut engine);
            assert_eq!(engine.candidates()[0], anchor);
            let ranked = engine.candidates().to_vec();
            for (n, text) in choices.iter().enumerate() {
                let index = ranked.iter().position(|row| &row.text == text).unwrap();
                assert!(index < 4);
                let label = engine.ibus_candidate_label(index).unwrap();
                assert!(label.chars().count() <= suzaku_map::ime::presentation::PREVIEW_CHARS);
                assert!(label.contains(endings[n]), "{label}");
                assert!(
                    ranked[index]
                        .label
                        .ends_with(&format!("{conversion}{} · AI", endings[n]))
                );
                assert!(ranked[index].label.starts_with('…'));
                engine.select_candidate_in_place(index);
                engine.edit_seed(text, SpellingEdit::Adopt);
                assert_eq!(engine.marked_text(), text);
                if n == 0 {
                    engine.edit_seed(&seed, SpellingEdit::UndoAdoption);
                    assert_eq!(engine.marked_text(), seed);
                    assert_eq!(engine.candidates(), ranked);
                } else {
                    assert_eq!(
                        engine.commit(CommitOptions { force: true }).text.as_ref(),
                        Some(text)
                    );
                }
            }
            assert!(requests.try_recv().is_err());
        }
    }
}

#[test]
fn continuation_charges_only_the_suffix_of_the_actual_anchor() {
    for (language, seed, local, accepted, over) in [
        ("en", "hel", "hello", "help", "hello!"),
        ("zh-Hans", "nihao", "你好", "你好呀", "你好世界"),
        ("ja", "  nihon", "", "  日", "  日本"),
    ] {
        let mut request = PredictionRequest::new(11, input(language, seed, local, ""));
        request.output = PredictionOutput::SentenceContinuation;
        request.limits.max_generated_chars = 1;
        let validate = |text| {
            PredictionResponse::new(&request, vec![candidate(text, None)]).validate_for(&request)
        };
        assert_eq!(validate(accepted), Ok(()));
        assert_eq!(validate(over), Err(PredictionError::InvalidResponse));
    }
}

#[test]
fn disabling_continuation_retires_an_inflight_request_without_erasing_local_rows() {
    let (mut engine, requests, replies) =
        controlled_output("en", true, PredictionOutput::SentenceContinuation);
    engine.seed("please preview ");
    let local = engine.candidates().to_vec();
    let (old, cancelled) = receive(&requests);
    engine.configure_prediction_provider(None);
    assert!(cancelled.is_cancelled());
    replies
        .send(Ok(PredictionResponse::new(
            &old,
            vec![candidate("please preview the draft.", None)],
        )))
        .unwrap();
    // Wait for the old worker to actually finish ignoring cancellation.
    assert!(matches!(
        requests.recv_timeout(Duration::from_secs(2)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
    assert!(!engine.poll_prediction());
    assert_eq!(engine.prediction_status(), PredictionStatus::Disabled);
    assert_eq!(engine.candidates(), local);
    assert_eq!(engine.snapshot().seed_text, "please preview ");
    assert!(engine.snapshot().committed_text.is_empty());
}

#[test]
fn continuation_coalesces_edits_and_discards_late_work_without_retrying() {
    let (mut engine, requests, replies) =
        controlled_output("en", true, PredictionOutput::SentenceContinuation);
    engine.seed("please");
    engine.seed("please preview ");
    let (old, cancelled) = receive(&requests);
    assert_eq!(old.input.seed_text, "please preview ");
    let new_seed = "please preview only ";
    engine.seed(new_seed);
    assert!(cancelled.is_cancelled());
    let local = engine.candidates().to_vec();
    assert!(local.iter().any(|row| row.text == new_seed));
    replies
        .send(Ok(PredictionResponse::new(
            &old,
            vec![candidate(
                "please preview all branches.",
                Some(PredictionKind::Sentence),
            )],
        )))
        .unwrap();
    let (current, _) = receive(&requests);
    assert_ne!(old.request_id, current.request_id);
    assert_eq!(current.input.seed_text, new_seed);
    assert!(!engine.poll_prediction());
    assert_eq!(engine.candidates(), local);
    replies.send(Err(PredictionError::Timeout)).unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_error(), Some(&PredictionError::Timeout));
    assert_eq!(engine.candidates(), local);
    assert_eq!(engine.snapshot().seed_text, new_seed);
    assert!(engine.snapshot().committed_text.is_empty());
    assert!(requests.recv_timeout(Duration::from_millis(500)).is_err());
}

#[test]
fn protocol_provider_adds_typed_words_and_sentences_without_implicit_commit() {
    let (mut engine, requests, replies) = controlled("en");
    engine.seed("hel");
    let anchors = engine.candidates()[..2].to_vec();
    let (request, _) = receive(&requests);
    request.validate().unwrap();
    assert_eq!(request.input.seed_text, "hel");
    let sentence = "hello from the model-neutral protocol.";
    replies
        .send(Ok(PredictionResponse::new(
            &request,
            vec![
                candidate("heliography", Some(PredictionKind::Word)),
                candidate(sentence, Some(PredictionKind::Sentence)),
            ],
        )))
        .unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
    for (item, anchor) in engine.candidates()[..2].iter().zip(&anchors) {
        assert_eq!(item.text, anchor.text);
        assert_eq!(item.kind, anchor.kind);
        assert_eq!(item.source, CandidateSource::Local);
    }
    for (text, kind) in [
        ("heliography", CandidateKind::Word),
        (sentence, CandidateKind::Sentence),
    ] {
        assert!(engine.candidates().iter().any(|item| {
            item.text == text && item.kind == kind && item.source == CandidateSource::Model
        }));
    }
    assert!(engine.candidates().iter().any(|item| item.text == "hel"));
    assert!(engine.snapshot().committed_text.is_empty());
    assert_eq!(engine.snapshot().seed_text, "hel");
    let index = engine
        .candidates()
        .iter()
        .position(|item| item.text == sentence)
        .unwrap();
    engine.select_candidate(index);
    assert!(engine.snapshot().committed_text.is_empty());
    let committed = engine.commit(CommitOptions { force: true });
    assert!(committed.ok);
    assert_eq!(committed.text.as_deref(), Some(sentence));
    assert!(engine.snapshot().seed_text.is_empty());
    assert!(engine.candidates().is_empty());
}

#[test]
fn sentence_only_protocol_replies_project_words_with_exact_extra_spacing_and_commit() {
    for (seed, gap) in [
        ("we need ", " "),
        ("we need\u{a0}", "\u{3000}"),
        ("  hello", "\u{a0}"),
    ] {
        let (mut engine, requests, replies) = controlled("en");
        engine.seed(seed);
        let (request, _) = receive(&requests);
        let word = format!("{seed}{gap}reliable");
        let sentence = format!("{word} backups.");
        replies
            .send(Ok(PredictionResponse::new(
                &request,
                vec![candidate(&sentence, Some(PredictionKind::Sentence))],
            )))
            .unwrap();
        settle(&mut engine);
        assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
        assert_eq!(engine.snapshot().seed_text, seed);
        assert!(engine.snapshot().committed_text.is_empty());
        assert!(
            engine
                .candidates()
                .iter()
                .any(|item| item.text == sentence && item.kind == CandidateKind::Sentence)
        );
        let index = engine
            .candidates()
            .iter()
            .position(|item| {
                item.text == word
                    && item.kind == CandidateKind::Word
                    && item.source == CandidateSource::Model
            })
            .expect("separate exact word projection");
        engine.select_candidate(index);
        assert_eq!(engine.selected_completion_text(true), Some(word.as_str()));
        assert!(engine.snapshot().committed_text.is_empty());
        let committed = engine.commit(CommitOptions { force: true });
        assert!(committed.ok);
        assert_eq!(committed.text.as_deref(), Some(word.as_str()));
        assert!(engine.snapshot().seed_text.is_empty());
        assert!(engine.undo().unwrap().committed_text.is_empty());
        assert!(engine.undo().is_none());
    }
}

#[test]
fn non_ibus_engine_accepts_protocol_kinds_and_keeps_local_candidates_on_failure() {
    let (mut engine, requests, replies) = controlled_with_mix("en", false);
    engine.seed("hel");
    let anchors = engine.candidates()[..2].to_vec();
    let (request, _) = receive(&requests);
    let sentence = "hello from the platform-neutral engine.";
    replies
        .send(Ok(PredictionResponse::new(
            &request,
            vec![
                candidate("heliography", Some(PredictionKind::Word)),
                candidate(sentence, Some(PredictionKind::Sentence)),
            ],
        )))
        .unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
    assert_eq!(&engine.candidates()[..2], anchors);
    for (text, kind) in [
        ("heliography", CandidateKind::Word),
        (sentence, CandidateKind::Sentence),
    ] {
        assert!(engine.candidates().iter().any(|item| {
            item.text == text && item.kind == kind && item.source == CandidateSource::Model
        }));
    }
    assert!(engine.snapshot().committed_text.is_empty());
    assert_eq!(engine.snapshot().seed_text, "hel");

    engine.seed("hel");
    let local = engine.candidates().to_vec();
    receive(&requests);
    replies.send(Err(PredictionError::Unavailable)).unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_status(), PredictionStatus::Unavailable);
    assert_eq!(engine.candidates(), local);
    assert!(engine.candidates().iter().any(|item| item.text == "hel"));
    assert_eq!(engine.snapshot().seed_text, "hel");
    assert!(engine.snapshot().committed_text.is_empty());
}

#[test]
fn legacy_bridge_filters_invalid_rows_without_erasing_valid_predictions() {
    use suzaku_map::languages::llm::{
        LegacyPredictionAdapter, LlmCompletion, LlmCompletionProvider, LlmCompletionRequest,
    };

    struct LegacyBatch;
    impl LlmCompletionProvider for LegacyBatch {
        fn provider_id(&self) -> &str {
            "legacy-protocol-fixture"
        }

        fn generate(&self, request: &LlmCompletionRequest) -> Vec<LlmCompletion> {
            assert_eq!(request.seed_text, "hel");
            assert_eq!(request.context_before_cursor, "only this session.");
            vec![
                LlmCompletion {
                    text: "heliography".into(),
                    score_bias: 0.7,
                    kind: Some(CandidateKind::Word),
                },
                LlmCompletion::default(),
                LlmCompletion {
                    text: "helium".into(),
                    score_bias: f32::NAN,
                    kind: None,
                },
                LlmCompletion {
                    text: "hello\0world".into(),
                    score_bias: 1.0,
                    kind: Some(CandidateKind::Sentence),
                },
                LlmCompletion {
                    text: "hello from the legacy provider.".into(),
                    score_bias: 0.6,
                    kind: Some(CandidateKind::Sentence),
                },
                LlmCompletion {
                    text: "hello with an untyped legacy continuation.".into(),
                    score_bias: 0.5,
                    kind: None,
                },
            ]
        }
    }

    let request = PredictionRequest::new(71, input("en", "hel", "hel", "only this session."));
    let bridge = LegacyPredictionAdapter(Arc::new(LegacyBatch));
    let mut unsupported = request.clone();
    unsupported.output = PredictionOutput::SentenceContinuation;
    assert_eq!(
        bridge.predict(&unsupported, &PredictionCancellation::default()),
        Err(PredictionError::UnsupportedProtocol)
    );
    let response = bridge
        .predict(&request, &PredictionCancellation::default())
        .unwrap();
    response.validate_for(&request).unwrap();
    assert_eq!(response.request_id, request.request_id);
    assert_eq!(response.candidates.len(), 3);
    for (item, text, kind, score) in [
        (
            &response.candidates[0],
            "heliography",
            Some(PredictionKind::Word),
            0.7,
        ),
        (
            &response.candidates[1],
            "hello from the legacy provider.",
            Some(PredictionKind::Sentence),
            0.6,
        ),
        (
            &response.candidates[2],
            "hello with an untyped legacy continuation.",
            None,
            0.5,
        ),
    ] {
        assert_eq!(item.text, text);
        assert_eq!(item.kind, kind);
        assert_eq!(item.score_bias, score);
    }
}

#[test]
fn protocol_keeps_chinese_and_japanese_conversion_and_literal_anchors() {
    for (language, seed, conversion, sentence) in [
        ("zh-Hans", "nihao", "你好", "你好，这是一条独立协议的预测。"),
        (
            "ja",
            "nihongo",
            "日本語",
            "日本語を毎日少しずつ練習しています。",
        ),
    ] {
        let (mut engine, requests, replies) = controlled(language);
        engine.seed(seed);
        let anchor = engine.candidates()[0].clone();
        let (request, _) = receive(&requests);
        assert_eq!(request.input.language_id, language);
        assert_eq!(request.input.seed_text, seed);
        assert_eq!(request.input.normalized_phrase, conversion);
        replies
            .send(Ok(PredictionResponse::new(
                &request,
                vec![candidate(sentence, Some(PredictionKind::Sentence))],
            )))
            .unwrap();
        settle(&mut engine);
        assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
        assert_eq!(engine.candidates()[0], anchor);
        assert!(engine.candidates().iter().any(|item| item.text == seed));
        assert!(engine.candidates().iter().any(|item| {
            item.text == sentence
                && item.kind == CandidateKind::Sentence
                && item.source == CandidateSource::Model
        }));
        assert!(engine.snapshot().committed_text.is_empty());
    }
}

#[test]
fn protocol_failures_keep_the_exact_local_pool_and_raw_draft() {
    for error in [
        PredictionError::Unavailable,
        PredictionError::Timeout,
        PredictionError::InvalidResponse,
        PredictionError::NoCandidates,
    ] {
        let (mut engine, requests, replies) = controlled("zh-Hans");
        engine.seed("zhong w ");
        let local = engine.candidates().to_vec();
        receive(&requests);
        replies.send(Err(error)).unwrap();
        settle(&mut engine);
        assert_eq!(engine.prediction_status(), PredictionStatus::Unavailable);
        assert_eq!(engine.candidates(), local);
        assert_eq!(engine.snapshot().seed_text, "zhong w ");
        assert!(engine.snapshot().committed_text.is_empty());
    }
}

#[test]
fn even_a_valid_candidate_with_the_wrong_response_id_is_discarded() {
    let (mut engine, requests, replies) = controlled("en");
    engine.seed("hel");
    let local = engine.candidates().to_vec();
    let (request, _) = receive(&requests);
    let mut response = PredictionResponse::new(
        &request,
        vec![candidate("heliography", Some(PredictionKind::Word))],
    );
    response.request_id = response.request_id.wrapping_add(1);
    replies.send(Ok(response)).unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_status(), PredictionStatus::Unavailable);
    assert_eq!(engine.candidates(), local);
}

#[test]
fn older_protocol_responses_cannot_replace_a_newer_draft() {
    let (mut engine, requests, replies) = controlled("en");
    engine.seed("hel");
    let (old, cancelled) = receive(&requests);
    engine.seed("newest");
    assert!(cancelled.is_cancelled());
    replies
        .send(Ok(PredictionResponse::new(
            &old,
            vec![candidate(
                "hello from the old draft.",
                Some(PredictionKind::Sentence),
            )],
        )))
        .unwrap();
    let (fresh, _) = receive(&requests);
    assert_ne!(old.request_id, fresh.request_id);
    assert_eq!(fresh.input.seed_text, "newest");
    engine.poll_prediction();
    assert!(
        !engine
            .candidates()
            .iter()
            .any(|item| item.text == "hello from the old draft.")
    );
    replies
        .send(Ok(PredictionResponse::new(
            &fresh,
            vec![candidate(
                "newest useful result.",
                Some(PredictionKind::Sentence),
            )],
        )))
        .unwrap();
    settle(&mut engine);
    assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
    assert!(
        engine
            .candidates()
            .iter()
            .any(|item| item.text == "newest useful result.")
    );
    assert_eq!(engine.snapshot().seed_text, "newest");
    assert!(engine.snapshot().committed_text.is_empty());
}

#[test]
fn focus_boundaries_clear_protocol_context_and_cancel_inflight_results() {
    let (mut engine, requests, replies) = controlled("en");
    engine.seed("hello");
    receive(&requests);
    replies.send(Err(PredictionError::NoCandidates)).unwrap();
    settle(&mut engine);
    let literal = engine
        .candidates()
        .iter()
        .position(|item| item.text == "hello")
        .unwrap();
    engine.select_candidate(literal);
    assert_eq!(
        engine.commit(CommitOptions { force: true }).text.as_deref(),
        Some("hello")
    );
    engine.seed("world");
    let (old, cancelled) = receive(&requests);
    assert_eq!(old.input.context_before_cursor, "hello");
    engine.clear_session_context();
    assert!(cancelled.is_cancelled());
    assert!(engine.snapshot().committed_text.is_empty());
    assert!(engine.snapshot().seed_text.is_empty());
    replies
        .send(Ok(PredictionResponse::new(
            &old,
            vec![candidate(
                "world from the old field.",
                Some(PredictionKind::Sentence),
            )],
        )))
        .unwrap();
    engine.seed("newest");
    let (fresh, _) = receive(&requests);
    assert_ne!(fresh.request_id, old.request_id);
    assert!(fresh.input.context_before_cursor.is_empty());
    replies.send(Err(PredictionError::NoCandidates)).unwrap();
    settle(&mut engine);
    assert!(
        !engine
            .candidates()
            .iter()
            .any(|item| item.text == "world from the old field.")
    );
    assert_eq!(engine.snapshot().seed_text, "newest");
    assert!(engine.snapshot().committed_text.is_empty());
}
