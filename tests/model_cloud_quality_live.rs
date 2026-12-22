//! Explicit one-request cloud QA, not a normal CI gate or a GUI/quality guarantee.
//! Configuration is in memory; no personal settings, input, history or keyring is read.
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use suzaku_map::{
    ime::{
        EngineConfig, PredictionStatus, SpellingEdit, XRTabletImeEngine,
        candidate_mix::{CandidateKind, CandidateSource},
    },
    model::{HttpModelProvider, ModelProtocol, ModelProviderConfig, ModelScope},
    prediction::{
        PredictionCancellation, PredictionCandidate, PredictionError, PredictionOutput,
        PredictionProvider, PredictionRequest, PredictionResponse,
    },
};

const ENDPOINT: &str = "https://api.openai.com/v1/chat/completions";
const MODELS: [&str; 2] = ["gpt-6.1-sol", "gpt-6-astra"];
const INPUT_NAMES: [&str; 6] = [
    "SUZAKU_MODEL_CLOUD_QA",
    "SUZAKU_MODEL_CLOUD_QA_ONCE",
    "SUZAKU_MODEL_CLOUD_QA_CONSENT",
    "SUZAKU_MODEL_CLOUD_QA_MODEL",
    "SUZAKU_MODEL_CLOUD_QA_LANGUAGE",
    "SUZAKU_MODEL_CLOUD_QA_KEY_ENV",
];
const MODE_ENV: &str = "SUZAKU_MODEL_CLOUD_QA_MODE";
const SCENARIO_ENV: &str = "SUZAKU_MODEL_CLOUD_QA_SCENARIO";
// Observation includes the typing pause and scheduler overhead. It never
// extends the provider deadline, including the shorter standard cloud budget.
const OBSERVATION_DEADLINE: Duration = Duration::from_millis(5500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Case {
    language: &'static str,
    seed: &'static str,
    output: PredictionOutput,
}

const CASES: [Case; 6] = [
    Case {
        language: "en",
        seed: "Could you sh",
        output: PredictionOutput::CompleteDraftReplacement,
    },
    Case {
        language: "zh-Hans",
        seed: "nihao",
        output: PredictionOutput::CompleteDraftReplacement,
    },
    Case {
        language: "ja",
        seed: "nihongo",
        output: PredictionOutput::CompleteDraftReplacement,
    },
    // Literal prefixes from prediction_protocol.rs. Include significant
    // whitespace and text outside the built-in phonetic conversion path.
    Case {
        language: "en",
        seed: "  Preview  only ",
        output: PredictionOutput::SentenceContinuation,
    },
    Case {
        language: "zh-Hans",
        seed: "乾，元亨",
        output: PredictionOutput::SentenceContinuation,
    },
    Case {
        language: "ja",
        seed: "この文だけ",
        output: PredictionOutput::SentenceContinuation,
    },
];

// Each fixed workflow starts from a keyboard spelling. The expected prefix is
// also checked against the local conversion *before* making a paid request.
const WORKFLOWS: [(Case, &str); 4] = [
    (
        Case {
            language: "en",
            seed: "Could you  resche",
            output: PredictionOutput::CompleteDraftReplacement,
        },
        "Could you  resche",
    ),
    (
        Case {
            language: "en",
            seed: "Please don't publish this until ",
            output: PredictionOutput::SentenceContinuation,
        },
        "Please don't publish this until ",
    ),
    (
        Case {
            language: "zh-Hans",
            seed: "mingtiankaihui",
            output: PredictionOutput::SentenceContinuation,
        },
        "明天开会",
    ),
    (
        Case {
            language: "ja",
            seed: "ashitanokaigi",
            output: PredictionOutput::SentenceContinuation,
        },
        "明日の会議",
    ),
];

// Long literal text followed by a reading exercises the same conversion
// boundary as continuing after adoption. The English spaces are intentional.
const LONG_DRAFTS: [(Case, &str); 3] = [
    (
        Case {
            language: "en",
            seed: "The figures in the last two columns still disagree.  Please don't send the report to the client until we've had a chance to ",
            output: PredictionOutput::SentenceContinuation,
        },
        "The figures in the last two columns still disagree.  Please don't send the report to the client until we've had a chance to ",
    ),
    (
        Case {
            language: "zh-Hans",
            seed: "为了防止大家用错版本，我们还在核对报告里最后两列的数据。在确认数字完全一致之前，请先不要把这份报告fagei",
            output: PredictionOutput::SentenceContinuation,
        },
        "为了防止大家用错版本，我们还在核对报告里最后两列的数据。在确认数字完全一致之前，请先不要把这份报告发给",
    ),
    (
        Case {
            language: "ja",
            seed: "資料の内容はまだ確認中ですので、関係者全員の確認が終わるまでは、このファイルを社外にkyouyuu",
            output: PredictionOutput::SentenceContinuation,
        },
        "資料の内容はまだ確認中ですので、関係者全員の確認が終わるまでは、このファイルを社外に共有",
    ),
];

impl Case {
    fn workflow_prefix(self) -> Option<&'static str> {
        WORKFLOWS
            .iter()
            .chain(&LONG_DRAFTS)
            .find(|(sample, _)| *sample == self)
            .map(|(_, prefix)| *prefix)
    }
}

struct Options {
    model: String,
    case: Case,
    credential_env: String,
}

impl Options {
    fn parse(mut read: impl FnMut(&str) -> Option<OsString>) -> Result<Self, &'static str> {
        let mut text = |name: &str| {
            read(name)
                .and_then(|value| value.into_string().ok())
                .ok_or("explicit QA settings are missing or non-Unicode")
        };
        for (name, required) in INPUT_NAMES[..3].iter().zip(["1", "1", "true"]) {
            if text(name)? != required {
                return Err("explicit one-request synthetic cloud consent is required");
            }
        }
        let model = text(INPUT_NAMES[3])?;
        if !MODELS.contains(&model.as_str()) {
            return Err("the requested model is outside this two-model QA authorization");
        }
        let language = text(INPUT_NAMES[4])?;
        let credential_env = text(INPUT_NAMES[5])?;
        if credential_env.starts_with("keyring:") {
            return Err("cloud QA accepts only an environment reference");
        }
        let output = match read(MODE_ENV) {
            None => PredictionOutput::default(),
            Some(value) => value
                .to_str()
                .and_then(PredictionOutput::from_mode_id)
                .ok_or("select standard or deep cloud QA")?,
        };
        let matches = |case: &Case| case.language == language && case.output == output;
        let case = match read(SCENARIO_ENV) {
            None => CASES.into_iter().find(matches),
            Some(scenario) if scenario == "workflow" => {
                WORKFLOWS.into_iter().map(|(case, _)| case).find(matches)
            }
            Some(scenario) if scenario == "long" => {
                LONG_DRAFTS.into_iter().map(|(case, _)| case).find(matches)
            }
            _ => None,
        }
        .ok_or("select exactly one fixed English, Chinese or Japanese QA case")?;
        let options = Self {
            model,
            case,
            credential_env,
        };
        // Name validation only. This does not look up or format its value.
        options
            .config()
            .validate()
            .map_err(|_| "invalid explicit credential environment reference")?;
        Ok(options)
    }

    fn config(&self) -> ModelProviderConfig {
        ModelProviderConfig {
            scope: ModelScope::Cloud,
            protocol: ModelProtocol::ChatCompletionsReasoning,
            cloud_consent: true,
            endpoint: ENDPOINT.into(),
            model: self.model.clone(),
            api_key_env: Some(self.credential_env.clone()),
            timeout_ms: if self.case.workflow_prefix().is_some() {
                ModelProviderConfig::AUTO_TIMEOUT_MS
            } else {
                5000
            },
            // This bounds visible output AND reasoning; it is not measured usage.
            max_tokens: 512,
            ..Default::default()
        }
    }
}

#[derive(Clone)]
struct Observation {
    elapsed_ms: u128,
    result: Result<PredictionResponse, PredictionError>,
}

/// The wrapper observes the production adapter, never substitutes a live result.
/// The atomic slot is claimed before delegation, including on error/timeout.
struct Once<P> {
    inner: P,
    case: Case,
    calls: AtomicUsize,
    observation: Mutex<Option<Observation>>,
}

impl<P> Once<P> {
    fn new(inner: P, case: Case) -> Self {
        Self {
            inner,
            case,
            calls: AtomicUsize::new(0),
            observation: Mutex::new(None),
        }
    }
}

impl<P: PredictionProvider> PredictionProvider for Once<P> {
    fn predict(
        &self,
        request: &PredictionRequest,
        cancellation: &PredictionCancellation,
    ) -> Result<PredictionResponse, PredictionError> {
        cancellation.check()?;
        if request.output != self.case.output
            || request.input.language_id != self.case.language
            || request.input.seed_text != self.case.seed
            || !request.input.context_before_cursor.is_empty()
            || self
                .case
                .workflow_prefix()
                .is_some_and(|prefix| request.input.normalized_phrase != prefix)
        {
            return Err(PredictionError::InvalidRequest);
        }
        if self
            .calls
            .compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(PredictionError::Unavailable);
        }
        let started = Instant::now();
        let result = self.inner.predict(request, cancellation);
        *self.observation.lock().unwrap() = Some(Observation {
            elapsed_ms: started.elapsed().as_millis(),
            result: result.clone(),
        });
        result
    }
}

fn rows(engine: &XRTabletImeEngine) -> Vec<Value> {
    engine
        .candidates()
        .iter()
        .map(|candidate| {
            json!({
                "text": candidate.text, "kind": candidate.kind.id(),
                "source": candidate.source.id(), "weight": candidate.score,
            })
        })
        .collect()
}

fn check_undo(engine: &mut XRTabletImeEngine, seed: &str, index: usize) -> bool {
    let ranked = engine.candidates().to_vec();
    let text = &ranked[index].text;
    engine.select_candidate_in_place(index);
    engine.edit_seed(text, SpellingEdit::Adopt);
    let adopted = engine.marked_text() == text
        && engine.snapshot().draft_text == *text
        && engine
            .candidates()
            .get(engine.selected_index())
            .is_some_and(|row| row.text == *text)
        && engine.snapshot().committed_text.is_empty();
    engine.edit_seed(seed, SpellingEdit::UndoAdoption);
    adopted
        && engine.marked_text() == seed
        && engine.prediction_status() == PredictionStatus::Ready
        && engine.selected_index() == 0
        && engine.candidates() == ranked
        && engine.snapshot().committed_text.is_empty()
}

fn measure<P: PredictionProvider + 'static>(
    options: &Options,
    provider: Arc<Once<P>>,
) -> (bool, Value) {
    let mut engine = XRTabletImeEngine::new(EngineConfig {
        default_language: options.case.language.into(),
        ..Default::default()
    });
    engine.set_preferences_enabled(false);
    engine.enable_ibus_candidate_mix();
    let wait = options.config().prediction_wait();
    engine.configure_input_prediction_with_wait(
        None,
        None,
        Some(provider.clone()),
        options.case.output,
        wait,
    );
    let started = Instant::now();
    engine.seed(options.case.seed);
    let before = rows(&engine);
    let anchor = engine.candidates().first().cloned();
    let deadline = started + OBSERVATION_DEADLINE;
    while engine.prediction_pending() && Instant::now() < deadline {
        engine.poll_prediction();
        if engine.prediction_pending() {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    let elapsed_ms = started.elapsed().as_millis();
    let status = engine.prediction_status();
    let snapshot = engine.snapshot();
    let after = rows(&engine);
    let model_rows = engine
        .candidates()
        .iter()
        .filter(|candidate| {
            candidate.source == CandidateSource::Model
                && matches!(
                    candidate.kind,
                    CandidateKind::Word | CandidateKind::Sentence
                )
        })
        .count();
    let observation = provider.observation.lock().unwrap().clone();
    let response = observation
        .as_ref()
        .and_then(|observed| observed.result.as_ref().ok());
    let anchor_preserved = anchor.as_ref().is_some_and(|local| {
        local.source == CandidateSource::Local && engine.candidates().first() == Some(local)
    });
    // A projected word alone cannot demonstrate that the full continuation
    // survived ranking. Select the exact model payload without committing it.
    let workflow_prefix = options.case.workflow_prefix();
    let sentence = engine.candidates().iter().position(|row| {
        row.source == CandidateSource::Model
            && row.kind == CandidateKind::Sentence
            && row
                .text
                .strip_prefix(workflow_prefix.unwrap_or(options.case.seed))
                .is_some_and(|tail| tail.chars().any(char::is_alphanumeric))
            && response.is_some_and(|r| r.candidates.iter().any(|raw| raw.text == row.text))
    });
    let deep = options.case.output == PredictionOutput::SentenceContinuation;
    let selection = sentence.filter(|_| deep).map(|index| {
        let expected = engine.candidates()[index].text.clone();
        let selected = engine.select_candidate(index);
        selected.seed_text == options.case.seed
            && selected.committed_text.is_empty()
            && engine.selected_completion_text(true) == Some(expected.as_str())
    });
    let undo = workflow_prefix.map(|_| {
        sentence.is_some_and(|index| index < 6 && check_undo(&mut engine, options.case.seed, index))
    });
    let preserved = snapshot.seed_text == options.case.seed && snapshot.committed_text.is_empty();
    let passed = status == PredictionStatus::Ready
        && response.is_some()
        && preserved
        && model_rows > 0
        && undo.is_none_or(|ok| ok && anchor_preserved)
        && (!deep || (anchor_preserved && selection == Some(true)))
        && provider.calls.load(Ordering::SeqCst) == 1;
    let adapter = match observation {
        Some(Observation {
            elapsed_ms,
            result: Ok(response),
        }) => json!({
            "outcome": "ok", "elapsed_ms": elapsed_ms,
            "candidates": response.candidates.iter().map(|candidate| json!({
                "text": candidate.text, "kind": candidate.kind,
                "score_bias": candidate.score_bias,
            })).collect::<Vec<_>>()
        }),
        Some(Observation {
            elapsed_ms,
            result: Err(error),
        }) => json!({
            "outcome": "error", "elapsed_ms": elapsed_ms, "error": format!("{error:?}"),
        }),
        None => json!({"outcome": "not_completed", "elapsed_ms": null}),
    };
    let summary = json!({
        "format": "suzaku-cloud-quality-v1", "passed": passed,
        "model": options.model, "endpoint": ENDPOINT,
        "protocol": options.config().protocol.id(), "reasoning_effort": "low",
        "max_completion_tokens": 512, "provider_timeout_ms": wait.timeout_ms(options.case.output),
        "workflow_prefix": workflow_prefix, "workflow_undo_without_resend": undo,
        "workflow_sentence_rank": sentence.filter(|_| workflow_prefix.is_some()).map(|index| index + 1),
        "observation_deadline_ms": OBSERVATION_DEADLINE.as_millis(),
        "language": options.case.language, "seed": options.case.seed,
        "completion_mode": options.case.output.mode_id(),
        "first_local_candidate_preserved": anchor_preserved,
        "deep_sentence_rank": sentence.filter(|_| deep).map(|index| index + 1),
        "deep_selection_without_commit": selection,
        "elapsed_ms": elapsed_ms, "prediction_status": format!("{status:?}"),
        "prediction_error": engine.prediction_error().map(|error| format!("{error:?}")),
        "adapter_calls": provider.calls.load(Ordering::SeqCst), "adapter": adapter,
        "draft_preserved_without_commit": preserved,
        "displayed_model_word_or_sentence_count": model_rows,
        "before": before, "after": after,
        "usage": null, "usage_status": "unavailable_adapter_does_not_expose_api_usage",
        "quality_scope": "one synthetic case; structural acceptance is not general language quality or GUI acceptance",
    });
    engine.cancel_prediction();
    (passed, summary)
}

#[test]
#[ignore = "explicit one-request cloud QA consent; fixed synthetic input; may incur API charges"]
fn authorized_cloud_model_single_synthetic_case() {
    let options = match Options::parse(|name| std::env::var_os(name)) {
        Ok(options) => options,
        Err(reason) => {
            println!(
                "SUZAKU_CLOUD_QUALITY_RESULT {}",
                json!({
                    "format": "suzaku-cloud-quality-v1", "passed": false,
                    "adapter_calls": 0, "stage": "authorization", "reason": reason,
                    "usage": null, "usage_status": "unavailable_no_request_performed",
                })
            );
            panic!("cloud QA authorization failed; no request was made");
        }
    };
    let provider = Arc::new(Once::new(
        HttpModelProvider::new(options.config()),
        options.case,
    ));
    let (passed, summary) = measure(&options, provider);
    println!("SUZAKU_CLOUD_QUALITY_RESULT {summary}");
    assert!(
        passed,
        "single live candidate case failed; no retry is authorized"
    );
}

#[cfg(test)]
mod fixture_tests {
    use super::*;
    use std::collections::BTreeMap;
    use suzaku_map::prediction::{PredictionInput, PredictionKind};

    fn settings() -> BTreeMap<&'static str, OsString> {
        INPUT_NAMES
            .into_iter()
            .zip(["1", "1", "true", MODELS[0], "en", "SUZAKU_SYNTHETIC_QA_KEY"])
            .map(|(key, value)| (key, value.into()))
            .collect()
    }

    fn parsed(settings: &BTreeMap<&str, OsString>) -> Result<Options, &'static str> {
        Options::parse(|name| {
            assert!(
                INPUT_NAMES.contains(&name) || name == MODE_ENV || name == SCENARIO_ENV,
                "preflight tried reading a credential or unrelated setting"
            );
            settings.get(name).cloned()
        })
    }

    fn options() -> Options {
        parsed(&settings()).unwrap()
    }

    fn request(case: Case) -> PredictionRequest {
        let mut request = PredictionRequest::new(
            1,
            PredictionInput {
                language_id: case.language.into(),
                seed_text: case.seed.into(),
                normalized_phrase: case.seed.into(),
                context_before_cursor: String::new(),
                confidence: 1.0,
                degraded: false,
            },
        );
        request.output = case.output;
        request
    }

    struct Fixed {
        calls: Arc<AtomicUsize>,
        result: Result<String, PredictionError>,
    }

    impl PredictionProvider for Fixed {
        fn predict(
            &self,
            request: &PredictionRequest,
            _: &PredictionCancellation,
        ) -> Result<PredictionResponse, PredictionError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.result.clone().map(|text| {
                PredictionResponse::new(
                    request,
                    vec![PredictionCandidate {
                        text,
                        score_bias: 0.6,
                        kind: Some(PredictionKind::Sentence),
                    }],
                )
            })
        }
    }

    #[test]
    fn parsing_is_explicit_and_never_reads_the_referenced_synthetic_credential() {
        let mut fields = settings();
        fields.insert(
            "SUZAKU_SYNTHETIC_QA_KEY",
            "SYNTHETIC_VALUE_NEVER_READ".into(),
        );
        let options = parsed(&fields).unwrap();
        let config = options.config();
        assert_eq!(config.endpoint, ENDPOINT);
        assert_eq!(config.protocol, ModelProtocol::ChatCompletionsReasoning);
        assert_eq!(config.scope, ModelScope::Cloud);
        assert!(config.cloud_consent);
        assert_eq!(config.max_tokens, 512);
        assert_eq!(config.timeout_ms, 5000);
        assert_eq!(
            config.api_key_env.as_deref(),
            Some("SUZAKU_SYNTHETIC_QA_KEY")
        );
        for name in INPUT_NAMES {
            let mut absent = settings();
            absent.remove(name);
            assert!(parsed(&absent).is_err());
        }
    }

    #[test]
    fn invalid_opt_ins_models_languages_and_credential_references_are_not_echoed() {
        for (name, invalid) in [
            (INPUT_NAMES[0], "0"),
            (INPUT_NAMES[1], "all"),
            (INPUT_NAMES[2], "yes"),
            (INPUT_NAMES[3], "SYNTHETIC_UNAUTHORIZED_MODEL"),
            (INPUT_NAMES[4], "all"),
            (INPUT_NAMES[5], "SYNTHETIC_LITERAL_KEY=NOT_A_KEY"),
            (INPUT_NAMES[5], "keyring:personal"),
            (INPUT_NAMES[5], ""),
            (MODE_ENV, "all"),
            (MODE_ENV, ""),
            (SCENARIO_ENV, "all"),
            (SCENARIO_ENV, ""),
        ] {
            let mut fields = settings();
            fields.insert(name, invalid.into());
            let error = parsed(&fields).err().expect("invalid QA options accepted");
            assert!(invalid.is_empty() || !error.contains(invalid));
        }
        assert_eq!(
            CASES.iter().map(|case| case.language).collect::<Vec<_>>(),
            ["en", "zh-Hans", "ja", "en", "zh-Hans", "ja"]
        );
        assert_eq!(
            CASES.iter().map(|case| case.seed).collect::<Vec<_>>(),
            [
                "Could you sh",
                "nihao",
                "nihongo",
                "  Preview  only ",
                "乾，元亨",
                "この文だけ"
            ]
        );
        for case in CASES {
            request(case).validate().unwrap();
        }
    }

    #[test]
    fn wrong_task_spelling_or_context_never_reaches_the_provider() {
        let case = CASES[3];
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Once::new(
            Fixed {
                calls: calls.clone(),
                result: Err(PredictionError::Timeout),
            },
            case,
        );
        let mut wrong_task = request(case);
        wrong_task.output = PredictionOutput::CompleteDraftReplacement;
        let mut wrong_seed = request(case);
        wrong_seed.input.seed_text = case.seed.trim().into();
        let mut with_context = request(case);
        with_context.input.context_before_cursor = "synthetic history".into();
        for invalid in [wrong_task, wrong_seed, with_context] {
            assert_eq!(
                provider.predict(&invalid, &PredictionCancellation::default()),
                Err(PredictionError::InvalidRequest)
            );
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(provider.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn deep_mode_requires_a_selectable_continuation_in_all_three_languages() {
        for (language, text, expected) in [
            ("en", "  Preview  only the changes in this project.", true),
            ("zh-Hans", "乾，元亨，利贞。", true),
            ("ja", "この文だけ確認してください。", true),
            ("en", "Preview only the changes.", false),
            ("zh-Hans", "乾，元亨", false),
            ("ja", "全文を変更します。", false),
        ] {
            let mut fields = settings();
            fields.insert(MODE_ENV, "deep".into());
            fields.insert(INPUT_NAMES[4], language.into());
            let options = parsed(&fields).unwrap();
            assert_eq!(options.case.output, PredictionOutput::SentenceContinuation);
            let calls = Arc::new(AtomicUsize::new(0));
            let provider = Arc::new(Once::new(
                Fixed {
                    calls: calls.clone(),
                    result: Ok(text.into()),
                },
                options.case,
            ));
            let (passed, summary) = measure(&options, provider);
            assert_eq!(passed, expected, "{summary}");
            assert_eq!(summary["completion_mode"], "deep");
            assert_eq!(summary["draft_preserved_without_commit"], true);
            assert_eq!(summary["first_local_candidate_preserved"], true);
            assert_eq!(summary["deep_selection_without_commit"] == true, expected);
            assert_eq!(summary["deep_sentence_rank"].is_number(), expected);
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn punctuation_after_a_conversion_is_not_a_successful_workflow() {
        let mut fields = settings();
        fields.insert(SCENARIO_ENV, "workflow".into());
        fields.insert(MODE_ENV, "deep".into());
        fields.insert(INPUT_NAMES[4], "zh-Hans".into());
        let options = parsed(&fields).unwrap();
        let provider = Arc::new(Once::new(
            Fixed {
                calls: Default::default(),
                result: Ok("明天开会。".into()),
            },
            options.case,
        ));
        let (passed, summary) = measure(&options, provider);
        assert!(!passed);
        assert_eq!(summary["prediction_error"], "NoCandidates");
        assert_eq!(summary["adapter_calls"], 1);
        assert!(summary["workflow_sentence_rank"].is_null());
        assert_eq!(summary["draft_preserved_without_commit"], true);
        assert_eq!(summary["after"], summary["before"]);
    }

    fn check_workflow(scenario: &str, case: Case, prefix: &str, text: String) {
        let mut fields = settings();
        fields.insert(SCENARIO_ENV, scenario.into());
        fields.insert(MODE_ENV, case.output.mode_id().into());
        fields.insert(INPUT_NAMES[4], case.language.into());
        let options = parsed(&fields).unwrap();
        assert_eq!(options.case, case);
        assert_eq!(options.case.workflow_prefix(), Some(prefix));
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Arc::new(Once::new(
            Fixed {
                calls: calls.clone(),
                result: Ok(text),
            },
            case,
        ));
        let mut wrong = request(case);
        wrong.input.normalized_phrase = "unrelated".into();
        assert_eq!(
            provider.predict(&wrong, &PredictionCancellation::default()),
            Err(PredictionError::InvalidRequest)
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        let (passed, summary) = measure(&options, provider);
        assert!(passed, "{summary}");
        assert_eq!(summary["workflow_undo_without_resend"], true);
        assert_eq!(
            summary["provider_timeout_ms"],
            if case.output == PredictionOutput::SentenceContinuation {
                5000
            } else {
                4000
            }
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn workflows_check_the_conversion_before_dispatch_and_restore_the_same_rows() {
        for ((case, prefix), text) in WORKFLOWS.into_iter().zip([
            "Could you  reschedule our meeting?",
            "Please don't publish this until the team approves it.",
            "明天开会前请确认时间。",
            "明日の会議について、詳細を確認したいと思います。",
        ]) {
            check_workflow("workflow", case, prefix, text.into());
        }
        let mut unsupported = settings();
        unsupported.insert(SCENARIO_ENV, "workflow".into());
        unsupported.insert(INPUT_NAMES[4], "ja".into());
        assert!(parsed(&unsupported).is_err());
    }

    #[test]
    fn long_drafts_require_a_verified_prefix_and_a_single_undoable_sentence() {
        for ((case, prefix), ending) in LONG_DRAFTS.into_iter().zip([
            "reconcile the discrepancies.",
            "其他人。",
            "しないでください。",
        ]) {
            let mut fields = settings();
            fields.insert(SCENARIO_ENV, "long".into());
            fields.insert(INPUT_NAMES[4], case.language.into());
            assert!(parsed(&fields).is_err());
            check_workflow("long", case, prefix, format!("{prefix}{ending}"));
        }
    }

    #[test]
    fn a_deep_timeout_leaves_the_original_spelling_and_local_page_available() {
        let mut fields = settings();
        fields.insert(MODE_ENV, "deep".into());
        let options = parsed(&fields).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Arc::new(Once::new(
            Fixed {
                calls: calls.clone(),
                result: Err(PredictionError::Timeout),
            },
            options.case,
        ));
        let (passed, summary) = measure(&options, provider);
        assert!(!passed);
        assert_eq!(summary["adapter"]["error"], "Timeout");
        assert_eq!(summary["prediction_status"], "Unavailable");
        assert_eq!(summary["seed"], "  Preview  only ");
        assert_eq!(summary["draft_preserved_without_commit"], true);
        assert_eq!(summary["first_local_candidate_preserved"], true);
        assert_eq!(summary["before"], summary["after"]);
        assert!(summary["deep_sentence_rank"].is_null());
        assert!(summary["deep_selection_without_commit"].is_null());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_claimed_provider_never_delegates_twice_even_after_failure() {
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Once::new(
            Fixed {
                calls: calls.clone(),
                result: Err(PredictionError::Timeout),
            },
            CASES[0],
        );
        let request = request(CASES[0]);
        let cancellation = PredictionCancellation::default();
        assert_eq!(
            provider.predict(&request, &cancellation),
            Err(PredictionError::Timeout)
        );
        assert_eq!(
            provider.predict(&request, &cancellation),
            Err(PredictionError::Unavailable)
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(provider.calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_worker_preservation_and_mixed_candidate_chain_rejects_fallback_only_results() {
        for result in [
            Err(PredictionError::Unavailable),
            Ok("lost exact raw draft prefix"),
        ] {
            let options = options();
            let calls = Arc::new(AtomicUsize::new(0));
            let provider = Arc::new(Once::new(
                Fixed {
                    calls: calls.clone(),
                    result: result.map(str::to_owned),
                },
                options.case,
            ));
            let (passed, summary) = measure(&options, provider);
            assert!(!passed);
            assert_eq!(summary["prediction_status"], "Unavailable");
            assert_eq!(summary["displayed_model_word_or_sentence_count"], 0);
            assert_eq!(summary["draft_preserved_without_commit"], true);
            assert!(!summary["after"].as_array().unwrap().is_empty());
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert!(summary["usage"].is_null());
        }
    }

    #[test]
    fn a_synthetic_provider_can_pass_the_same_real_worker_and_mixed_chain_without_network() {
        let options = options();
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Arc::new(Once::new(
            Fixed {
                calls: calls.clone(),
                result: Ok("Could you share a synthetic constellation?".into()),
            },
            options.case,
        ));
        let (passed, summary) = measure(&options, provider);
        assert!(passed, "{summary}");
        assert_eq!(summary["adapter"]["outcome"], "ok");
        assert_eq!(summary["prediction_status"], "Ready");
        assert_eq!(summary["draft_preserved_without_commit"], true);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(summary["usage"].is_null());
    }
}
