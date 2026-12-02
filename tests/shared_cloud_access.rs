//! Synthetic, synchronous gate scenarios; no credentials, network, sleeps or UI.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};
use suzaku_map::languages::translation::{
    TranslationError, TranslationLanguage, TranslationProvider, TranslationRequest,
};
use suzaku_map::prediction::{
    PredictionCancellation, PredictionCandidate, PredictionError, PredictionInput,
    PredictionProvider, PredictionRequest, PredictionResponse,
};
use suzaku_map::shared_services::{
    CloudAccessError, CloudAccessGate, CloudCapability, SharedPredictionProvider,
    SharedSessionHandle, SharedTranslationProvider,
};

struct PredictionBackend<F> {
    calls: Arc<AtomicUsize>,
    run: F,
}

impl<F> PredictionProvider for PredictionBackend<F>
where
    F: Fn(
            &PredictionRequest,
            &PredictionCancellation,
        ) -> Result<PredictionResponse, PredictionError>
        + Send
        + Sync,
{
    fn predict(
        &self,
        request: &PredictionRequest,
        cancellation: &PredictionCancellation,
    ) -> Result<PredictionResponse, PredictionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        (self.run)(request, cancellation)
    }
}

struct TranslationBackend<F> {
    calls: Arc<AtomicUsize>,
    run: F,
}

impl<F> TranslationProvider for TranslationBackend<F>
where
    F: Fn(&TranslationRequest) -> Result<String, TranslationError> + Send + Sync,
{
    fn translate(&self, request: &TranslationRequest) -> Result<String, TranslationError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        (self.run)(request)
    }
}

fn prediction_backend<F>(run: F) -> (Arc<dyn PredictionProvider>, Arc<AtomicUsize>)
where
    F: Fn(
            &PredictionRequest,
            &PredictionCancellation,
        ) -> Result<PredictionResponse, PredictionError>
        + Send
        + Sync
        + 'static,
{
    let calls = Arc::new(AtomicUsize::new(0));
    (
        Arc::new(PredictionBackend {
            calls: calls.clone(),
            run,
        }),
        calls,
    )
}

fn translation_backend<F>(run: F) -> (Arc<dyn TranslationProvider>, Arc<AtomicUsize>)
where
    F: Fn(&TranslationRequest) -> Result<String, TranslationError> + Send + Sync + 'static,
{
    let calls = Arc::new(AtomicUsize::new(0));
    (
        Arc::new(TranslationBackend {
            calls: calls.clone(),
            run,
        }),
        calls,
    )
}

fn login() -> (Arc<CloudAccessGate>, SharedSessionHandle) {
    let gate = Arc::new(CloudAccessGate::default());
    let handle = gate
        .replace_verified_session(Instant::now() + Duration::from_secs(60))
        .unwrap();
    (gate, handle)
}

fn request() -> PredictionRequest {
    PredictionRequest::new(
        7,
        PredictionInput {
            language_id: "en".into(),
            seed_text: "hel".into(),
            normalized_phrase: "hel".into(),
            context_before_cursor: String::new(),
            confidence: 1.0,
            degraded: false,
        },
    )
}

fn response(request: &PredictionRequest) -> PredictionResponse {
    PredictionResponse::new(
        request,
        vec![PredictionCandidate {
            text: "hello".into(),
            score_bias: 0.5,
            kind: None,
        }],
    )
}

fn translation_request() -> TranslationRequest {
    TranslationRequest {
        text: "Hello?".into(),
        source: Some(TranslationLanguage::English),
        target: TranslationLanguage::ChineseSimplified,
    }
}

#[test]
fn default_and_unconsented_gates_never_call_either_backend() {
    let (gate, handle) = login();
    let (pred, pred_calls) = prediction_backend(|request, _| Ok(response(request)));
    let (trans, trans_calls) = translation_backend(|_| Ok("你好？".into()));
    for (target, expected) in [
        (
            Arc::new(CloudAccessGate::default()),
            PredictionError::MissingCredentials,
        ),
        (gate.clone(), PredictionError::CloudConsentRequired),
    ] {
        let prediction =
            SharedPredictionProvider::new(target.clone(), handle.clone(), pred.clone());
        let translation = SharedTranslationProvider::new(target, handle.clone(), trans.clone());
        assert_eq!(
            prediction.predict(&request(), &PredictionCancellation::default()),
            Err(expected.clone())
        );
        assert_eq!(
            translation.translate(&translation_request()),
            Err(TranslationError::Provider(expected))
        );
    }
    assert_eq!(pred_calls.load(Ordering::SeqCst), 0);
    assert_eq!(trans_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn capabilities_are_independent_and_cloned_handles_bind_the_same_session() {
    let (gate, handle) = login();
    let (pred, pred_calls) = prediction_backend(|request, _| Ok(response(request)));
    let (trans, trans_calls) = translation_backend(|_| Ok("你好？".into()));
    let prediction = SharedPredictionProvider::new(gate.clone(), handle.clone(), pred);
    let translation = SharedTranslationProvider::new(gate.clone(), handle.clone(), trans);
    gate.set_consent(&handle.clone(), CloudCapability::Prediction, true)
        .unwrap();
    assert!(
        prediction
            .predict(&request(), &PredictionCancellation::default())
            .is_ok()
    );
    assert_eq!(
        translation.translate(&translation_request()),
        Err(TranslationError::Provider(
            PredictionError::CloudConsentRequired
        ))
    );
    gate.set_consent(&handle, CloudCapability::Translation, true)
        .unwrap();
    gate.set_consent(&handle, CloudCapability::Prediction, false)
        .unwrap();
    assert_eq!(
        prediction.predict(&request(), &PredictionCancellation::default()),
        Err(PredictionError::CloudConsentRequired)
    );
    assert_eq!(
        translation.translate(&translation_request()),
        Ok("你好？".into())
    );
    assert_eq!(pred_calls.load(Ordering::SeqCst), 1);
    assert_eq!(trans_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn foreign_and_replaced_handles_cannot_authorize_or_logout_the_current_session() {
    let (gate, first) = login();
    let (other_gate, foreign) = login();
    assert_eq!(
        gate.set_consent(&foreign, CloudCapability::Prediction, true),
        Err(CloudAccessError::StaleSession)
    );
    assert_eq!(gate.logout(&foreign), Err(CloudAccessError::StaleSession));
    assert_eq!(
        other_gate.logout(&first),
        Err(CloudAccessError::StaleSession)
    );
    let (foreign_backend, foreign_calls) = prediction_backend(|request, _| Ok(response(request)));
    let foreign_prediction = SharedPredictionProvider::new(gate.clone(), foreign, foreign_backend);
    assert_eq!(
        foreign_prediction.predict(&request(), &PredictionCancellation::default()),
        Err(PredictionError::Cancelled)
    );
    assert_eq!(foreign_calls.load(Ordering::SeqCst), 0);
    gate.set_consent(&first, CloudCapability::Prediction, true)
        .unwrap();
    gate.set_consent(&first, CloudCapability::Translation, true)
        .unwrap();
    // There is deliberately no account payload: even the same verified account
    // logging in again must receive a new handle and fresh, disabled consents.
    let current = gate
        .replace_verified_session(Instant::now() + Duration::from_secs(60))
        .unwrap();
    assert_eq!(
        gate.set_consent(&first, CloudCapability::Translation, true),
        Err(CloudAccessError::StaleSession)
    );
    assert_eq!(gate.logout(&first), Err(CloudAccessError::StaleSession));
    let (backend, calls) = prediction_backend(|request, _| Ok(response(request)));
    let stale = SharedPredictionProvider::new(gate.clone(), first, backend.clone());
    let fresh = SharedPredictionProvider::new(gate.clone(), current.clone(), backend);
    assert_eq!(
        stale.predict(&request(), &PredictionCancellation::default()),
        Err(PredictionError::Cancelled)
    );
    assert_eq!(
        fresh.predict(&request(), &PredictionCancellation::default()),
        Err(PredictionError::CloudConsentRequired)
    );
    let (backend, translation_calls) = translation_backend(|_| Ok("你好？".into()));
    let translation = SharedTranslationProvider::new(gate.clone(), current.clone(), backend);
    assert_eq!(
        translation.translate(&translation_request()),
        Err(TranslationError::Provider(
            PredictionError::CloudConsentRequired
        ))
    );
    gate.set_consent(&current, CloudCapability::Prediction, true)
        .unwrap();
    assert!(
        fresh
            .predict(&request(), &PredictionCancellation::default())
            .is_ok()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(translation_calls.load(Ordering::SeqCst), 0);
}

#[derive(Clone, Copy)]
enum Change {
    Revoke,
    Reauthorize,
    Replace,
    LogoutAndLogin,
}

fn change_access(
    gate: &CloudAccessGate,
    handle: &SharedSessionHandle,
    capability: CloudCapability,
    change: Change,
) {
    match change {
        Change::Revoke | Change::Reauthorize => {
            gate.set_consent(handle, capability, false).unwrap();
            if matches!(change, Change::Reauthorize) {
                gate.set_consent(handle, capability, true).unwrap();
            }
        }
        Change::Replace | Change::LogoutAndLogin => {
            if matches!(change, Change::LogoutAndLogin) {
                gate.logout(handle).unwrap();
            }
            let next = gate
                .replace_verified_session(Instant::now() + Duration::from_secs(60))
                .unwrap();
            gate.set_consent(&next, capability, true).unwrap();
        }
    }
}

#[test]
fn prediction_drops_late_successes_and_errors_after_reentrant_access_changes() {
    for change in [
        Change::Revoke,
        Change::Reauthorize,
        Change::Replace,
        Change::LogoutAndLogin,
    ] {
        for backend_error in [false, true] {
            let (gate, handle) = login();
            gate.set_consent(&handle, CloudCapability::Prediction, true)
                .unwrap();
            let changed_gate = gate.clone();
            let changed_handle = handle.clone();
            let (backend, calls) = prediction_backend(move |request, _| {
                // This synchronous reentry also proves no gate lock crosses a backend call.
                change_access(
                    &changed_gate,
                    &changed_handle,
                    CloudCapability::Prediction,
                    change,
                );
                if backend_error {
                    Err(PredictionError::HttpStatus(401))
                } else {
                    Ok(response(request))
                }
            });
            let prediction = SharedPredictionProvider::new(gate, handle, backend);
            assert_eq!(
                prediction.predict(&request(), &PredictionCancellation::default()),
                Err(PredictionError::Cancelled)
            );
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        }
    }
}

#[test]
fn translation_drops_late_successes_and_errors_after_reentrant_access_changes() {
    for change in [
        Change::Revoke,
        Change::Reauthorize,
        Change::Replace,
        Change::LogoutAndLogin,
    ] {
        for backend_error in [false, true] {
            let (gate, handle) = login();
            gate.set_consent(&handle, CloudCapability::Translation, true)
                .unwrap();
            let changed_gate = gate.clone();
            let changed_handle = handle.clone();
            let (backend, calls) = translation_backend(move |_| {
                change_access(
                    &changed_gate,
                    &changed_handle,
                    CloudCapability::Translation,
                    change,
                );
                if backend_error {
                    Err(TranslationError::Provider(PredictionError::HttpStatus(401)))
                } else {
                    Ok("你好？".into())
                }
            });
            let translation = SharedTranslationProvider::new(gate, handle, backend);
            assert_eq!(
                translation.translate(&translation_request()),
                Err(TranslationError::Provider(PredictionError::Cancelled))
            );
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        }
    }
}

#[test]
fn repeated_enabled_consent_keeps_prediction_and_translation_leases_valid() {
    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Prediction, true)
        .unwrap();
    let changed_gate = gate.clone();
    let changed_handle = handle.clone();
    let (backend, _) = prediction_backend(move |request, _| {
        changed_gate
            .set_consent(&changed_handle, CloudCapability::Prediction, true)
            .unwrap();
        Ok(response(request))
    });
    let prediction = SharedPredictionProvider::new(gate, handle, backend);
    assert!(
        prediction
            .predict(&request(), &PredictionCancellation::default())
            .is_ok()
    );

    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Translation, true)
        .unwrap();
    let changed_gate = gate.clone();
    let changed_handle = handle.clone();
    let (backend, _) = translation_backend(move |_| {
        changed_gate
            .set_consent(&changed_handle, CloudCapability::Translation, true)
            .unwrap();
        Ok("你好？".into())
    });
    let translation = SharedTranslationProvider::new(gate, handle, backend);
    assert_eq!(
        translation.translate(&translation_request()),
        Ok("你好？".into())
    );
}

#[test]
fn changing_the_other_capability_does_not_invalidate_an_authorized_result() {
    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Prediction, true)
        .unwrap();
    let changed_gate = gate.clone();
    let changed_handle = handle.clone();
    let (backend, _) = prediction_backend(move |request, _| {
        changed_gate
            .set_consent(&changed_handle, CloudCapability::Translation, true)
            .unwrap();
        Ok(response(request))
    });
    let prediction = SharedPredictionProvider::new(gate, handle, backend);
    assert!(
        prediction
            .predict(&request(), &PredictionCancellation::default())
            .is_ok()
    );

    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Translation, true)
        .unwrap();
    let changed_gate = gate.clone();
    let changed_handle = handle.clone();
    let (backend, _) = translation_backend(move |_| {
        changed_gate
            .set_consent(&changed_handle, CloudCapability::Prediction, true)
            .unwrap();
        Ok("你好？".into())
    });
    let translation = SharedTranslationProvider::new(gate, handle, backend);
    assert_eq!(
        translation.translate(&translation_request()),
        Ok("你好？".into())
    );
}

#[test]
fn logout_blocks_both_capabilities_and_expired_session_cannot_be_issued() {
    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Prediction, true)
        .unwrap();
    gate.set_consent(&handle, CloudCapability::Translation, true)
        .unwrap();
    gate.logout(&handle).unwrap();
    assert_eq!(
        gate.set_consent(&handle, CloudCapability::Prediction, true),
        Err(CloudAccessError::MissingSession)
    );
    assert!(matches!(
        gate.replace_verified_session(Instant::now()),
        Err(CloudAccessError::ExpiredSession)
    ));
    let (pred, pred_calls) = prediction_backend(|request, _| Ok(response(request)));
    let (trans, trans_calls) = translation_backend(|_| Ok("你好？".into()));
    let prediction = SharedPredictionProvider::new(gate.clone(), handle.clone(), pred);
    let translation = SharedTranslationProvider::new(gate, handle, trans);
    assert_eq!(
        prediction.predict(&request(), &PredictionCancellation::default()),
        Err(PredictionError::MissingCredentials)
    );
    assert_eq!(
        translation.translate(&translation_request()),
        Err(TranslationError::Provider(
            PredictionError::MissingCredentials
        ))
    );
    assert_eq!(pred_calls.load(Ordering::SeqCst), 0);
    assert_eq!(trans_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn prediction_preserves_request_limits_response_validation_and_cancellation() {
    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Prediction, true)
        .unwrap();
    let (backend, calls) = prediction_backend(|request, _| Ok(response(request)));
    let prediction = SharedPredictionProvider::new(gate.clone(), handle.clone(), backend);
    let mut invalid = request();
    invalid.input.seed_text = "x".repeat(257);
    assert_eq!(
        prediction.predict(&invalid, &PredictionCancellation::default()),
        Err(PredictionError::InvalidRequest)
    );
    invalid = request();
    invalid.version = 99;
    assert_eq!(
        prediction.predict(&invalid, &PredictionCancellation::default()),
        Err(PredictionError::UnsupportedProtocol)
    );
    let cancelled = PredictionCancellation::default();
    cancelled.cancel();
    assert_eq!(
        prediction.predict(&request(), &cancelled),
        Err(PredictionError::Cancelled)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let mut narrow = request();
    narrow.limits.max_generated_chars = 1;
    assert_eq!(
        prediction.predict(&narrow, &PredictionCancellation::default()),
        Err(PredictionError::InvalidResponse)
    );
    for invalid_response in 0..4 {
        let (backend, _) = prediction_backend(move |request, _| {
            let mut result = response(request);
            match invalid_response {
                0 => result.request_id += 1,
                1 => result.version += 1,
                2 => result.candidates[0].text = "bad\0text".into(),
                _ => result.candidates = vec![result.candidates[0].clone(); 7],
            }
            Ok(result)
        });
        let prediction = SharedPredictionProvider::new(gate.clone(), handle.clone(), backend);
        let expected = if invalid_response == 1 {
            PredictionError::UnsupportedProtocol
        } else {
            PredictionError::InvalidResponse
        };
        assert_eq!(
            prediction.predict(&request(), &PredictionCancellation::default()),
            Err(expected)
        );
    }
    let during = PredictionCancellation::default();
    let cancel_during = during.clone();
    let (backend, _) = prediction_backend(move |request, cancellation| {
        assert!(!cancellation.is_cancelled());
        cancel_during.cancel();
        assert!(cancellation.is_cancelled());
        Ok(response(request))
    });
    let prediction = SharedPredictionProvider::new(gate, handle, backend);
    assert_eq!(
        prediction.predict(&request(), &during),
        Err(PredictionError::Cancelled)
    );
}

#[test]
fn translation_preserves_input_output_script_and_question_checks() {
    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Translation, true)
        .unwrap();
    let (backend, calls) = translation_backend(|_| Ok("你好？".into()));
    let translation = SharedTranslationProvider::new(gate.clone(), handle.clone(), backend);
    let mut invalid = translation_request();
    invalid.text = "x".repeat(1001);
    assert_eq!(
        translation.translate(&invalid),
        Err(TranslationError::InputTooLong)
    );
    invalid.text = "private\0text".into();
    assert_eq!(
        translation.translate(&invalid),
        Err(TranslationError::InvalidText)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    for (output, expected) in [
        (
            "".into(),
            TranslationError::Provider(PredictionError::InvalidResponse),
        ),
        (
            "文".repeat(2001),
            TranslationError::Provider(PredictionError::ResponseTooLarge),
        ),
        (
            "你好\0？".into(),
            TranslationError::Provider(PredictionError::InvalidResponse),
        ),
        ("你好。".into(), TranslationError::LostQuestionForm),
    ] {
        let (backend, _) = translation_backend(move |_| Ok(output.clone()));
        let translation = SharedTranslationProvider::new(gate.clone(), handle.clone(), backend);
        assert_eq!(translation.translate(&translation_request()), Err(expected));
    }
    let (backend, _) = translation_backend(|_| Ok("Hello world?".into()));
    let translation = SharedTranslationProvider::new(gate, handle, backend);
    let mut source = translation_request();
    source.text = "Hello world?".into();
    assert_eq!(
        translation.translate(&source),
        Err(TranslationError::WrongLanguage)
    );
}

#[test]
fn unchanged_access_returns_original_backend_errors_without_retries() {
    let (gate, handle) = login();
    gate.set_consent(&handle, CloudCapability::Prediction, true)
        .unwrap();
    gate.set_consent(&handle, CloudCapability::Translation, true)
        .unwrap();
    let (pred, pred_calls) = prediction_backend(|_, _| Err(PredictionError::Timeout));
    let (trans, trans_calls) =
        translation_backend(|_| Err(TranslationError::Provider(PredictionError::HttpStatus(429))));
    let prediction = SharedPredictionProvider::new(gate.clone(), handle.clone(), pred);
    let translation = SharedTranslationProvider::new(gate, handle, trans);
    assert_eq!(
        prediction.predict(&request(), &PredictionCancellation::default()),
        Err(PredictionError::Timeout)
    );
    assert_eq!(
        translation.translate(&translation_request()),
        Err(TranslationError::Provider(PredictionError::HttpStatus(429)))
    );
    assert_eq!(pred_calls.load(Ordering::SeqCst), 1);
    assert_eq!(trans_calls.load(Ordering::SeqCst), 1);
}
