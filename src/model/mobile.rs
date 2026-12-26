//! One credential-bound Android request. The keyboard supplies its own
//! composition and optional Write excerpt. Never consult desktop settings,
//! a live editor or chat.
use super::{
    CompletionPolicy, DeviceRequest, HttpModelProvider, ModelConnection, ModelProtocol,
    ModelProviderConfig, ModelScope,
};
use crate::{
    languages::BuiltinLanguage,
    prediction::{
        PredictionCancellation, PredictionError, PredictionInput, PredictionOutput,
        PredictionRequest,
    },
};
use std::time::{Duration, Instant};

/// Parse the explicitly selected wire format without consulting a service URL
/// or model name. Different tasks can share a destination and use different
/// profiles. Legacy profiles retain their existing token budgets.
pub(crate) struct MobileModel {
    pub(crate) identity: ModelConnection,
    pub(crate) effort: Option<&'static str>,
    pub(crate) chat_tokens: u32,
    completion_tokens: u32,
}

pub(crate) fn connection(
    endpoint: String,
    model: String,
    protocol: &str,
) -> Result<MobileModel, PredictionError> {
    use ModelProtocol::{ChatCompletions, ChatCompletionsReasoning as Chat, OpenAiCompatible};
    let (protocol, effort, completion_tokens, chat_tokens) = match protocol {
        "openai-compatible" => (OpenAiCompatible, None, 512, 1024),
        "compatible-none" => (OpenAiCompatible, Some("none"), 512, 1024),
        "compatible-low" => (OpenAiCompatible, Some("low"), 1536, 2048),
        "compatible-high" => (OpenAiCompatible, Some("high"), 3072, 4096),
        "chat-completions" => (ChatCompletions, Some("none"), 512, 1024),
        "chat-completions-provider" => (Chat, None, 1024, 2048),
        "chat-completions-low" => (Chat, Some("low"), 512, 1024),
        "chat-completions-medium" => (Chat, Some("medium"), 1536, 2048),
        "chat-completions-high" => (Chat, Some("high"), 3072, 4096),
        "chat-completions-xhigh" => (Chat, Some("xhigh"), 4096, 4096),
        _ => return Err(PredictionError::InvalidEndpoint),
    };
    let connection = ModelConnection {
        scope: ModelScope::Cloud,
        protocol,
        endpoint,
        model,
        api_key_env: None,
    };
    connection.validate()?;
    Ok(MobileModel {
        identity: connection,
        effort,
        chat_tokens,
        completion_tokens,
    })
}

/// Capture the user's input limits before queueing the job. The deadline
/// includes time spent unlocking the credential and never extends on send.
#[derive(Clone)]
pub(crate) struct TypingTicket {
    pub(crate) cancellation: PredictionCancellation,
    wait_ms: u64,
    choices: usize,
}

impl TypingTicket {
    pub(crate) fn new(wait_ms: i64, choices: i32) -> Option<Self> {
        if !matches!(wait_ms, 3000 | 5000 | 12000) || !(1..=3).contains(&choices) {
            return None;
        }
        let deadline = Instant::now() + Duration::from_millis(wait_ms as u64);
        Some(Self {
            cancellation: PredictionCancellation::until(deadline),
            wait_ms: wait_ms as u64,
            choices: choices as usize,
        })
    }
}

fn continuation(
    id: u64,
    language: BuiltinLanguage,
    spelling: String,
) -> Result<PredictionRequest, PredictionError> {
    if id == 0 || spelling.chars().any(char::is_control) {
        return Err(PredictionError::InvalidRequest);
    }
    // Do not pin a Chinese/Japanese reading to a possible local homophone.
    // The common prediction policy still protects literal text and rejects
    // echoes and punctuation-only continuations.
    let mut request = PredictionRequest::new(
        id,
        PredictionInput {
            language_id: language.id().into(),
            seed_text: spelling,
            normalized_phrase: String::new(),
            context_before_cursor: String::new(),
            confidence: 1.0,
            degraded: false,
        },
    );
    request.output = PredictionOutput::SentenceContinuation;
    request.limits.max_candidates = 3;
    request.validate()?;
    Ok(request)
}

fn provider(
    model: MobileModel,
    ticket: &TypingTicket,
    seed: &str,
) -> Result<HttpModelProvider, PredictionError> {
    let connection = model.identity;
    if connection.scope != ModelScope::Cloud
        || connection.api_key_env.is_some()
        || matches!(
            connection.protocol,
            ModelProtocol::Ollama | ModelProtocol::Auto
        )
    {
        return Err(PredictionError::InvalidEndpoint);
    }
    let mut provider = HttpModelProvider::new(ModelProviderConfig {
        scope: connection.scope,
        protocol: connection.protocol,
        cloud_consent: true,
        endpoint: connection.endpoint,
        model: connection.model,
        api_key_env: None,
        max_tokens: model.completion_tokens,
        ..ModelProviderConfig::default()
    });
    // After a wheel selection the model sees the selected text as its
    // entire draft. A generic "continue" tends to ask the same question
    // again on each turn. Keep the shared language, prefix and JSON rules.
    if seed.trim_end().ends_with(['。', '？', '！', '.', '?', '!']) {
        provider.config.system_prompt = "Keep writing as the same speaker. The draft already \
            expresses a complete thought. Add a brief, complementary detail or an easy \
            alternative. Never rephrase an earlier question, repeat a greeting or echo an \
            idea already expressed. Prefer fewer suggestions to filler or paraphrases."
            .into();
    }
    provider.completion = CompletionPolicy {
        slots: ticket.choices,
        effort: model.effort,
        token_ceiling: model.completion_tokens,
        wait_ms: Some(ticket.wait_ms),
    };
    Ok(provider)
}

/// A separate, user-selected writing excerpt, not a larger editor context
/// budget. Only the editable suffix participates in replacement validation.
#[derive(Default)]
pub(crate) struct WritingContext<'a> {
    pub(crate) before: &'a str,
    pub(crate) whole: bool,
}

impl WritingContext<'_> {
    fn validate(&self, spelling: &str) -> Result<(), PredictionError> {
        let limit = if self.whole { 4096 } else { 256 };
        if self.before.len() > limit * 4
            || self.before.chars().count() + spelling.chars().count() > limit
            || self.before.chars().any(|c| c.is_control() && c != '\n')
        {
            return Err(PredictionError::InvalidRequest);
        }
        Ok(())
    }
}

pub(crate) fn predict(
    model: MobileModel,
    id: u64,
    language: BuiltinLanguage,
    spelling: String,
    writing: WritingContext<'_>,
    token: &[u8],
    ticket: &TypingTicket,
) -> Result<Vec<String>, PredictionError> {
    let cancellation = &ticket.cancellation;
    cancellation.check()?;
    let mut request = continuation(id, language, spelling)?;
    writing.validate(&request.input.seed_text)?;
    request.limits.max_candidates = ticket.choices;
    let provider = provider(model, ticket, &request.input.seed_text)?;
    let device = DeviceRequest {
        credential: token,
        workspace_before: writing.before,
    };
    let response = provider.predict_with_identity(&request, cancellation, Some(device))?;
    Ok(response
        .candidates
        .into_iter()
        .map(|candidate| candidate.text)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prediction::policy::accepts_replacement;

    #[test]
    fn phone_compositions_have_no_history_and_allow_new_readings() {
        for (language, seed, good, bad) in [
            (
                BuiltinLanguage::English,
                "The meeting starts at",
                "The meeting starts at the usual time.",
                "Other text",
            ),
            (
                BuiltinLanguage::ChineseSimplified,
                "qianyuanheng",
                "乾元亨利贞。",
                "qianyuanheng!",
            ),
            (
                BuiltinLanguage::Japanese,
                "ashita",
                "明日は晴れるといいですね。",
                "ashita tomorrow",
            ),
        ] {
            let task = continuation(1, language, seed.into()).unwrap();
            assert_eq!(task.input.seed_text, seed);
            assert!(task.input.context_before_cursor.is_empty());
            assert!(task.input.normalized_phrase.is_empty());
            assert!(accepts_replacement(good, &task));
            assert!(!accepts_replacement(bad, &task));
        }
        for seed in ["", "   ", "a\nb", &"字".repeat(257)] {
            assert_eq!(
                continuation(1, BuiltinLanguage::English, seed.into()),
                Err(PredictionError::InvalidRequest)
            );
        }
        assert!(continuation(1, BuiltinLanguage::Japanese, "𠮷".repeat(256)).is_ok());
    }

    #[test]
    fn workspace_budget_includes_both_parts_and_never_enlarges_the_editable_suffix() {
        for (whole, limit) in [(false, 256), (true, 4096)] {
            let before = "𠮷".repeat(limit - 2);
            let writing = WritingContext {
                before: &before,
                whole,
            };
            assert_eq!(writing.validate("你好"), Ok(()));
            assert_eq!(
                writing.validate("你好吗"),
                Err(PredictionError::InvalidRequest)
            );
        }
        for before in ["\r", "\0", "a\u{7f}b"] {
            assert_eq!(
                WritingContext {
                    before,
                    whole: true
                }
                .validate("ok"),
                Err(PredictionError::InvalidRequest)
            );
        }
        assert_eq!(
            WritingContext {
                before: "line one\n",
                whole: false
            }
            .validate("two"),
            Ok(())
        );
        assert!(continuation(12, BuiltinLanguage::English, "x".repeat(257)).is_err());
    }

    #[test]
    fn phone_limits_are_bound_to_the_job_before_it_can_start() {
        for (wait, cap) in [(5000, 0), (3000, 4), (1000, 2), (12001, 3), (-1, 1)] {
            assert!(TypingTicket::new(wait, cap).is_none());
        }
        for wait in [3000, 5000, 12000] {
            let ticket = TypingTicket::new(wait, 2).unwrap();
            let model = connection(
                "https://example.org/chat".into(),
                "a/b-1".into(),
                "chat-completions-medium",
            )
            .unwrap();
            let provider = provider(model, &ticket, "hello").unwrap();
            assert_eq!(provider.completion.wait_ms, Some(wait as u64));
            assert_eq!(provider.completion.slots, 2);
            ticket.cancellation.cancel();
            assert!(ticket.cancellation.is_cancelled());
        }
    }

    #[test]
    fn completed_mobile_sentences_advance_without_changing_the_output_contract() {
        for (language, seed, advance) in [
            (BuiltinLanguage::English, "Do you have a minute? ", true),
            (
                BuiltinLanguage::ChineseSimplified,
                "明天下午有空吗？想和你聊聊。",
                true,
            ),
            (BuiltinLanguage::Japanese, "また明日！", true),
            (BuiltinLanguage::English, "Could you send me the", false),
            (BuiltinLanguage::ChineseSimplified, "mingtianxiawu", false),
            (BuiltinLanguage::Japanese, "ashitaha", false),
        ] {
            let model = connection(
                "https://example.org/chat".into(),
                "model".into(),
                "chat-completions-low",
            )
            .unwrap();
            let ticket = TypingTicket::new(5000, 3).unwrap();
            let provider = provider(model, &ticket, seed).unwrap();
            let task = continuation(1, language, seed.into()).unwrap();
            let body = provider.prediction_body(&task, provider.reply_format(&task));
            let json: serde_json::Value = serde_json::from_str(&body).unwrap();
            let instruction = json["messages"][0]["content"].as_str().unwrap();
            assert_eq!(instruction.contains("same speaker"), advance);
            assert!(instruction.contains("Return only JSON"));
            assert!(!instruction.contains(seed));
            if advance {
                assert!(instruction.contains("raw_composition exactly"));
            }
        }
    }

    #[test]
    fn phone_uses_only_an_explicit_https_model_and_profile() {
        for (endpoint, model, profile) in [
            ("http://127.0.0.1:10000/chat", "m", "chat-completions"),
            ("https://example.org/chat", "auto", "openai-compatible"),
            ("https://example.org/chat", "m", "auto"),
            ("https://example.org/chat", "m", "chat-completions-unknown"),
        ] {
            assert!(connection(endpoint.into(), model.into(), profile).is_err());
        }
    }
}
