//! Explicit assistant HTTP requests. No discovery, prediction prompt or retry.
use super::{DEFAULT_MODEL, MAX_RESPONSE_BYTES, ModelProtocol, ModelProviderConfig, transport};
use crate::assistant::{
    AssistantCancellation, AssistantConfig, AssistantError, AssistantPolicy, AssistantProvider,
    AssistantRequest, AssistantResponse, AssistantRole, MAX_PROPOSAL_CANDIDATES,
    MAX_PROPOSAL_TEXT_SCALARS, MAX_REPLY_CHARS, MAX_RESPONSE_BYTES as MAX_ASSISTANT_RESPONSE_BYTES,
    operations::{argument_choices, available_operations},
};
use crate::model::{ModelConnection, ModelScope};
use crate::prediction::PredictionError;
use serde_json::{Map, Value, json};

const MAX_REQUEST_BYTES: usize = 32 * 1024;

/// Owns assistant-only consent and policy. Construction performs no I/O.
/// Deliberately no Debug: connection details and conversation stay out of logs.
pub struct HttpAssistantProvider {
    connection: ModelConnection,
    policy: AssistantPolicy,
    cloud_consent: bool,
}

impl HttpAssistantProvider {
    pub fn new(config: AssistantConfig) -> Result<Self, AssistantError> {
        config.validate()?;
        if !config.enabled {
            return Err(AssistantError::Disabled);
        }
        let connection = config
            .connection
            .ok_or(AssistantError::InvalidConfiguration)?;
        if connection.scope == ModelScope::Cloud && !config.cloud_consent {
            return Err(AssistantError::CloudConsentRequired);
        }
        // Unlike the prediction adapter, this explicit task does not discover
        // installed models or silently change its selected recipient identity.
        if connection.model == DEFAULT_MODEL {
            return Err(AssistantError::ModelRequired);
        }
        Ok(Self {
            connection,
            policy: config.policy,
            cloud_consent: config.cloud_consent,
        })
    }

    fn uses_ollama_api(&self) -> bool {
        match self.connection.protocol {
            ModelProtocol::Ollama => true,
            ModelProtocol::Auto => self.connection.endpoint.ends_with("/api/chat"),
            _ => false,
        }
    }

    fn request_body(&self, request: &AssistantRequest) -> Result<String, AssistantError> {
        let effort =
            (self.connection.protocol == ModelProtocol::ChatCompletionsReasoning).then_some("low");
        self.request_with_instruction(request, instruction(), effort)
    }

    fn request_with_instruction(
        &self,
        request: &AssistantRequest,
        system: String,
        effort: Option<&str>,
    ) -> Result<String, AssistantError> {
        request.validate()?;
        if request.policy != self.policy {
            return Err(AssistantError::InvalidRequest);
        }
        let mut messages = vec![json!({"role":"system", "content":system})];
        messages.extend(request.messages.iter().map(|message| {
            json!({
                "role": match message.role {
                    AssistantRole::User => "user",
                    AssistantRole::Assistant => "assistant",
                },
                "content": message.text,
            })
        }));
        let mut body = json!({
            "model": self.connection.model,
            "messages": messages,
            "stream": false,
        });
        if self.uses_ollama_api() {
            body["format"] = reply_schema();
            body["options"] = json!({
                "temperature": self.policy.temperature_tenths as f32 / 10.0,
                "num_predict": self.policy.max_tokens,
                "num_ctx": 16384,
            });
            body["keep_alive"] = json!("5m");
        } else {
            let compatible_effort =
                self.connection.protocol == ModelProtocol::OpenAiCompatible && effort.is_some();
            if !compatible_effort {
                body["n"] = json!(1);
            }
            body["response_format"] = json!({"type":"json_object"});
            match self.connection.protocol {
                ModelProtocol::ChatCompletions => {
                    body["max_completion_tokens"] = json!(self.policy.max_tokens);
                    body["reasoning_effort"] = json!("none");
                    body["temperature"] = json!(self.policy.temperature_tenths as f32 / 10.0);
                }
                ModelProtocol::ChatCompletionsReasoning => {
                    body["max_completion_tokens"] = json!(self.policy.max_tokens);
                    if let Some(level) = effort {
                        body["reasoning_effort"] = json!(level);
                    }
                }
                ModelProtocol::OpenAiCompatible if compatible_effort => {
                    body["max_tokens"] = json!(self.policy.max_tokens);
                    body["reasoning_effort"] = json!(effort);
                }
                _ => {
                    body["max_tokens"] = json!(self.policy.max_tokens);
                    body["temperature"] = json!(self.policy.temperature_tenths as f32 / 10.0);
                }
            }
        }
        let body = body.to_string();
        if body.len() > MAX_REQUEST_BYTES {
            return Err(AssistantError::InvalidRequest);
        }
        Ok(body)
    }

    #[cfg(any(target_os = "android", test))]
    pub(crate) fn respond_mobile(
        &self,
        request: &AssistantRequest,
        cancellation: &AssistantCancellation,
        token: &[u8],
        effort: Option<&str>,
        surface: crate::assistant::mobile::Surface,
    ) -> Result<Vec<String>, AssistantError> {
        cancellation.check()?;
        if self.connection.scope != ModelScope::Cloud || self.uses_ollama_api() {
            return Err(AssistantError::InvalidConfiguration);
        }
        let body = self.request_with_instruction(
            request,
            crate::assistant::mobile::instruction(surface),
            effort,
        )?;
        let result = transport::request_with_identity(
            &self.transport_config(),
            "POST",
            Some(&body),
            cancellation.remaining()?,
            Some(cancellation.prediction_cancellation()),
            Some(token),
        );
        cancellation.check()?;
        let (message, proposal) = response_parts(&result.map_err(transport_error)?, false)?;
        let response =
            crate::assistant::mobile::prepare_reply(surface, request, message, proposal)?;
        cancellation.check()?;
        Ok(response)
    }

    fn transport_config(&self) -> ModelProviderConfig {
        // Every field is explicit: sharing HTTP machinery imports no prediction
        // instructions, consent, handwriting context or generation budget.
        ModelProviderConfig {
            scope: self.connection.scope,
            protocol: self.connection.protocol,
            api_key_env: self.connection.api_key_env.clone(),
            cloud_consent: self.cloud_consent,
            endpoint: self.connection.endpoint.clone(),
            model: self.connection.model.clone(),
            system_prompt: String::new(),
            max_tokens: self.policy.max_tokens,
            temperature_tenths: self.policy.temperature_tenths,
            timeout_ms: self.policy.timeout_ms,
            handwriting_hint: None,
        }
    }
}

impl AssistantProvider for HttpAssistantProvider {
    fn connection(&self) -> &ModelConnection {
        &self.connection
    }

    fn respond(
        &self,
        request: &AssistantRequest,
        cancellation: &AssistantCancellation,
    ) -> Result<AssistantResponse, AssistantError> {
        cancellation.check()?;
        let body = self.request_body(request)?;
        let config = self.transport_config();
        let timeout = cancellation.remaining()?;
        let result = transport::request_with_cancel(
            &config,
            "POST",
            Some(&body),
            timeout,
            Some(cancellation.prediction_cancellation()),
        );
        cancellation.check()?;
        let body = result.map_err(transport_error)?;
        let response = parse_response(&body, self.uses_ollama_api(), request)?;
        cancellation.check()?;
        Ok(response)
    }
}

fn transport_error(error: PredictionError) -> AssistantError {
    match error {
        PredictionError::Cancelled => AssistantError::Cancelled,
        PredictionError::Timeout => AssistantError::Timeout,
        PredictionError::CloudConsentRequired => AssistantError::CloudConsentRequired,
        PredictionError::MissingCredentials => AssistantError::CredentialsMissing,
        PredictionError::HttpStatus(401 | 403) => AssistantError::AccessDenied,
        PredictionError::HttpStatus(429) => AssistantError::RateLimited,
        PredictionError::HttpStatus(402) => AssistantError::QuotaExceeded,
        PredictionError::InvalidEndpoint => AssistantError::InvalidConfiguration,
        PredictionError::InvalidRequest | PredictionError::UnsupportedProtocol => {
            AssistantError::InvalidRequest
        }
        PredictionError::InvalidResponse
        | PredictionError::ResponseTooLarge
        | PredictionError::NoCandidates => AssistantError::InvalidResponse,
        _ => AssistantError::ProviderUnavailable,
    }
}

fn instruction() -> String {
    let operations: Vec<_> = available_operations()
        .map(|spec| {
            let arguments: Map<String, Value> = spec
                .parameters
                .iter()
                .filter(|(name, _)| *name != "revision")
                .map(|(name, kind)| {
                    (
                        (*name).into(),
                        argument_choices(name).map_or_else(|| json!(kind), |values| json!(values)),
                    )
                })
                .collect();
            json!({"operation":spec.name, "arguments":arguments})
        })
        .collect();
    let max_index = MAX_PROPOSAL_CANDIDATES - 1;
    format!(
        "You are Suzaku's assistant. Answer the user's explicit conversation. Output exactly one JSON object with exactly message (a nonempty string of at most {MAX_REPLY_CHARS} Unicode scalars) and proposal (null, or one object with exactly operation and arguments). No Markdown wrappers. A proposal is untrusted data for later user review, never an action or a claim of execution. Never invent a grant, capability, host, input-field target, context, revision, request_id or version. No shell, commit or account actions. You cannot see the IME draft, candidates, clipboard, application or account state. Ask the user for missing information. Use null unless one of these proposal shapes is appropriate. Each arguments object must contain exactly its listed fields. integer means a canonical unsigned decimal STRING, not a JSON number; candidate arguments use a zero-based index from 0 to {max_index}, with actual availability checked later by the application. string arguments are at most {MAX_PROPOSAL_TEXT_SCALARS} Unicode scalars with no control characters. For typing completion, suggest standard for words or deep for sentences. A mode change never enables predictions or grants consent. Use page_next or page_previous to move by a page. Use candidates.adopt_selected with empty arguments to keep writing from the highlighted candidate. Use candidates.adopt for an explicit index. Both leave the text editable. To undo a candidate choice, propose candidates.undo_adoption with empty arguments. Never substitute backspace or a guessed replacement for undo. settings.language.set changes the input language. translation.prepare only opens the translation tool with target as the output language. Never supply text for this operation or claim it was sent. An array lists allowed argument values. Allowed shapes: {}",
        Value::Array(operations)
    )
}

fn reply_schema() -> Value {
    let mut proposals = vec![json!({"type":"null"})];
    proposals.extend(available_operations().map(|spec| {
        let arguments: Map<String, Value> = spec
            .parameters
            .iter()
            .filter(|(name, _)| *name != "revision")
            .map(|(name, kind)| {
                (
                    (*name).into(),
                    match (*kind, argument_choices(name)) {
                        ("string", Some(values)) => json!({"type":"string", "enum":values}),
                        ("integer", _) => json!({"type":"string", "enum":
                            (0..MAX_PROPOSAL_CANDIDATES).map(|index| index.to_string()).collect::<Vec<_>>() }),
                        _ => json!({"type":"string", "maxLength":MAX_PROPOSAL_TEXT_SCALARS}),
                    },
                )
            })
            .collect();
        let required: Vec<_> = arguments.keys().cloned().collect();
        json!({"type":"object", "additionalProperties":false,
            "properties":{
                "operation":{"const":spec.name},
                "arguments":{"type":"object", "additionalProperties":false,
                    "properties":arguments, "required":required}
            }, "required":["operation","arguments"]})
    }));
    json!({"type":"object", "additionalProperties":false,
        "properties":{
            "message":{"type":"string", "minLength":1, "maxLength":MAX_REPLY_CHARS},
            "proposal":{"anyOf":proposals}
        }, "required":["message","proposal"]})
}

fn parse_response(
    body: &str,
    ollama: bool,
    request: &AssistantRequest,
) -> Result<AssistantResponse, AssistantError> {
    let (message, raw) = response_parts(body, ollama)?;
    if !raw.is_null() && !raw.is_object() {
        return Err(AssistantError::InvalidResponse);
    }
    let response = AssistantResponse {
        version: request.version,
        request_id: request.request_id,
        message,
        proposal: serde_json::from_value(raw).map_err(|_| AssistantError::InvalidResponse)?,
    };
    response.validate_for(request)?;
    Ok(response)
}

fn response_parts(body: &str, ollama: bool) -> Result<(String, Value), AssistantError> {
    let invalid = AssistantError::InvalidResponse;
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(invalid);
    }
    let envelope = crate::strict_json::parse(body.as_bytes()).map_err(|_| invalid)?;
    let content = if ollama {
        if envelope["done"] != true || !completed_reason(envelope.get("done_reason")) {
            return Err(invalid);
        }
        checked_message(&envelope["message"])?
    } else {
        let choices = envelope["choices"].as_array().ok_or(invalid)?;
        // Request n=1. Never merge proposals or fall through from a malformed
        // structured choice into another choice or a plain-text interpretation.
        if choices.len() != 1 || !completed_reason(choices[0].get("finish_reason")) {
            return Err(invalid);
        }
        checked_message(&choices[0]["message"])?
    };
    if content.len() > MAX_ASSISTANT_RESPONSE_BYTES {
        return Err(invalid);
    }
    let value = crate::strict_json::parse(content.as_bytes()).map_err(|_| invalid)?;
    let object = value.as_object().ok_or(invalid)?;
    if object.len() != 2 || !object.contains_key("message") || !object.contains_key("proposal") {
        return Err(invalid);
    }
    let message = object["message"].as_str().ok_or(invalid)?.to_owned();
    Ok((message, object["proposal"].clone()))
}

fn completed_reason(value: Option<&Value>) -> bool {
    matches!(value, None | Some(Value::Null)) || value.is_some_and(|reason| reason == "stop")
}

fn checked_message(message: &Value) -> Result<&str, AssistantError> {
    let invalid = AssistantError::InvalidResponse;
    let message = message.as_object().ok_or(invalid)?;
    if message.get("role").is_some_and(|role| role != "assistant")
        || ["tool_calls", "function_call", "refusal", "audio"]
            .iter()
            .any(|field| message.get(*field).is_some_and(|value| !value.is_null()))
    {
        return Err(invalid);
    }
    message
        .get("content")
        .and_then(Value::as_str)
        .ok_or(invalid)
}

#[cfg(test)]
mod tests {
    use super::super::test_server;
    use super::*;
    use crate::assistant::{AssistantMessage, AssistantSession, PROTOCOL_VERSION};
    use std::{
        net::TcpListener,
        sync::{Arc, mpsc},
        thread,
        time::{Duration, Instant},
    };

    fn config(protocol: ModelProtocol, endpoint: &str) -> AssistantConfig {
        AssistantConfig {
            enabled: true,
            connection: Some(ModelConnection {
                scope: ModelScope::Local,
                protocol,
                endpoint: endpoint.into(),
                model: "synthetic-assistant-model".into(),
                api_key_env: None,
            }),
            policy: AssistantPolicy {
                timeout_ms: 1000,
                max_tokens: 333,
                temperature_tenths: 7,
            },
            cloud_consent: false,
        }
    }
    fn request(policy: &AssistantPolicy) -> AssistantRequest {
        AssistantRequest {
            version: PROTOCOL_VERSION,
            request_id: 71,
            messages: vec![AssistantMessage {
                role: AssistantRole::User,
                text: "Explicit assistant message".into(),
            }],
            policy: policy.clone(),
        }
    }
    fn wire(content: &str, ollama: bool) -> String {
        if ollama {
            json!({"done":true,"done_reason":"stop","message":{"role":"assistant","content":content}}).to_string()
        } else {
            json!({"choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":content}}]}).to_string()
        }
    }
    fn reply() -> String {
        json!({"message":"Synthetic response", "proposal":null}).to_string()
    }

    #[test]
    fn construction_is_offline_and_requires_own_enabled_consent_and_explicit_model() {
        assert!(matches!(
            HttpAssistantProvider::new(AssistantConfig::default()),
            Err(AssistantError::Disabled)
        ));
        let mut configured = config(ModelProtocol::Ollama, "http://127.0.0.1:9/api/chat");
        configured.connection.as_mut().unwrap().model = DEFAULT_MODEL.into();
        assert!(matches!(
            HttpAssistantProvider::new(configured),
            Err(AssistantError::ModelRequired)
        ));
        let mut configured = config(
            ModelProtocol::ChatCompletions,
            "https://models.example.invalid/v1/chat/completions",
        );
        let connection = configured.connection.as_mut().unwrap();
        connection.scope = ModelScope::Cloud;
        connection.api_key_env = Some("SUZAKU_SYNTHETIC_NEVER_READ_DURING_CONSTRUCTION".into());
        assert!(matches!(
            HttpAssistantProvider::new(configured.clone()),
            Err(AssistantError::CloudConsentRequired)
        ));
        configured.cloud_consent = true;
        assert!(HttpAssistantProvider::new(configured).is_ok());
    }

    #[test]
    fn proposal_catalog_schema_and_preparation_share_static_constraints() {
        let schema = reply_schema();
        let variants = schema["properties"]["proposal"]["anyOf"]
            .as_array()
            .unwrap();
        assert_eq!(variants[0], json!({"type":"null"}));
        let expected: Vec<_> = crate::assistant::operations::available_operations().collect();
        assert_eq!(expected.iter().filter(|s| s.native).count(), 29);
        assert_eq!(expected.len(), 33);
        assert_eq!(variants.len(), expected.len() + 1);
        for (variant, spec) in variants[1..].iter().zip(expected) {
            assert_eq!(variant["properties"]["operation"]["const"], spec.name);
            let fields = &variant["properties"]["arguments"]["properties"];
            assert!(fields.get("revision").is_none());
            let mut arguments = Map::new();
            for (name, kind) in spec
                .parameters
                .iter()
                .filter(|(name, _)| *name != "revision")
            {
                match *kind {
                    "integer" => {
                        let permitted: Vec<_> = (0..32).map(|index| index.to_string()).collect();
                        assert_eq!(fields[*name]["enum"], json!(permitted));
                        arguments.insert((*name).into(), json!("31"));
                    }
                    "string" if *name == "mode" => {
                        assert_eq!(fields[*name]["enum"], json!(["standard", "deep"]));
                        arguments.insert((*name).into(), json!("deep"));
                    }
                    "string" if *name == "language" => {
                        assert_eq!(fields[*name]["enum"], json!(["zh-Hans", "en", "ja"]));
                        arguments.insert((*name).into(), json!("ja"));
                    }
                    "string" if *name == "target" => {
                        assert_eq!(
                            fields[*name]["enum"],
                            json!(["en", "zh-Hans", "ja", "ko", "es", "fr", "de", "pt"])
                        );
                        arguments.insert((*name).into(), json!("fr"));
                    }
                    "string" => {
                        assert_eq!(fields[*name]["maxLength"], 256);
                        arguments.insert((*name).into(), json!("literal 日本語"));
                    }
                    _ => panic!("unexpected advertised argument type"),
                }
            }
            let prepared = crate::assistant::AssistantProposal {
                operation: spec.name.into(),
                arguments: Value::Object(arguments),
            }
            .prepare()
            .unwrap();
            assert_eq!(prepared.operation(), spec.name);
        }
        assert!(instruction().contains("zero-based index from 0 to 31"));
        assert!(instruction().contains("candidates.adopt_selected with empty arguments"));
        assert!(instruction().contains("candidates.undo_adoption with empty arguments"));
    }

    #[test]
    fn protocol_frames_use_only_assistant_messages_policy_and_static_proposals() {
        for protocol in [
            ModelProtocol::Auto,
            ModelProtocol::Ollama,
            ModelProtocol::OpenAiCompatible,
            ModelProtocol::ChatCompletions,
            ModelProtocol::ChatCompletionsReasoning,
        ] {
            let configured = config(protocol, "http://127.0.0.1:9/api/chat");
            let provider = HttpAssistantProvider::new(configured.clone()).unwrap();
            let body: Value =
                serde_json::from_str(&provider.request_body(&request(&configured.policy)).unwrap())
                    .unwrap();
            assert_eq!(body["model"], "synthetic-assistant-model");
            assert_eq!(body["stream"], false);
            assert_eq!(body["messages"].as_array().unwrap().len(), 2);
            assert_eq!(body["messages"][1]["content"], "Explicit assistant message");
            let prompt = body["messages"][0]["content"].as_str().unwrap();
            assert!(prompt.contains("suzaku.draft.replace"));
            assert!(prompt.contains(r#""mode":["standard","deep"]"#));
            assert!(prompt.contains("suzaku.completion.set"));
            assert!(!prompt.contains("suzaku.settings.revision"));
            assert!(!prompt.contains("suzaku.language.set"));
            assert!(!prompt.contains("\"revision\":\"integer\""));
            assert!(!prompt.contains(crate::model::DEFAULT_IME_SYSTEM_PROMPT));
            assert!(body.get("request_id").is_none());
            if provider.uses_ollama_api() {
                assert_eq!(body["options"]["num_predict"], 333);
                assert_eq!(body["format"]["additionalProperties"], false);
                assert!(body.get("max_tokens").is_none());
            } else {
                assert_eq!(body["n"], 1);
                assert_eq!(body["response_format"]["type"], "json_object");
                if protocol == ModelProtocol::OpenAiCompatible {
                    assert_eq!(body["max_tokens"], 333);
                } else {
                    assert_eq!(body["max_completion_tokens"], 333);
                    assert_eq!(
                        body["reasoning_effort"],
                        if protocol == ModelProtocol::ChatCompletions {
                            "none"
                        } else {
                            "low"
                        }
                    );
                }
                assert_eq!(
                    body.get("temperature").is_none(),
                    protocol == ModelProtocol::ChatCompletionsReasoning
                );
            }
            let transport = provider.transport_config();
            assert!(transport.system_prompt.is_empty());
            assert!(transport.handwriting_hint.is_none());
            assert_eq!(transport.max_tokens, 333);
            assert!(!transport.cloud_consent);
        }
        let configured = config(
            ModelProtocol::Auto,
            "http://127.0.0.1:9/v1/chat/completions",
        );
        let provider = HttpAssistantProvider::new(configured.clone()).unwrap();
        assert!(!provider.uses_ollama_api());
        let body: Value =
            serde_json::from_str(&provider.request_body(&request(&configured.policy)).unwrap())
                .unwrap();
        assert_eq!(body["max_tokens"], 333);
    }

    #[test]
    fn serialized_request_bound_accounts_for_json_escaping_and_rejects_policy_drift() {
        let configured = config(
            ModelProtocol::OpenAiCompatible,
            "http://127.0.0.1:9/chat/completions",
        );
        let provider = HttpAssistantProvider::new(configured.clone()).unwrap();
        let mut candidate = request(&configured.policy);
        candidate.messages = (0..15)
            .map(|index| AssistantMessage {
                role: if index % 2 == 0 {
                    AssistantRole::User
                } else {
                    AssistantRole::Assistant
                },
                text: "\"".repeat(1024),
            })
            .collect();
        assert!(candidate.validate().is_ok());
        assert!(matches!(
            provider.request_body(&candidate),
            Err(AssistantError::InvalidRequest)
        ));
        candidate.messages.truncate(1);
        candidate.policy.max_tokens += 1;
        assert!(matches!(
            provider.request_body(&candidate),
            Err(AssistantError::InvalidRequest)
        ));
        let configured = config(ModelProtocol::Ollama, "http://127.0.0.1:9/api/chat");
        let provider = HttpAssistantProvider::new(configured.clone()).unwrap();
        let mut context = request(&configured.policy);
        context.messages = (0..15)
            .map(|index| AssistantMessage {
                role: if index % 2 == 0 {
                    AssistantRole::User
                } else {
                    AssistantRole::Assistant
                },
                text: "x".repeat(if index % 2 == 0 { 1024 } else { 1170 }),
            })
            .collect();
        context.messages[1].text.push_str("xx");
        assert_eq!(
            context
                .messages
                .iter()
                .map(|message| message.text.len())
                .sum::<usize>(),
            crate::assistant::MAX_CONTEXT_BYTES
        );
        assert!(context.validate().is_ok());
        assert!(
            provider
                .request_body(&context)
                .is_ok_and(|body| body.len() <= MAX_REQUEST_BYTES)
        );
        for message in &mut context.messages {
            message.text = "\"".repeat(message.text.len());
        }
        assert!(context.validate().is_ok());
        assert!(matches!(
            provider.request_body(&context),
            Err(AssistantError::InvalidRequest)
        ));
    }

    #[test]
    fn structured_replies_receive_only_host_version_and_request_id() {
        let request = request(&AssistantPolicy::default());
        let content = json!({"message":"Prepared for review", "proposal":{
            "operation":"suzaku.draft.replace", "arguments":{"text":"synthetic replacement"}
        }})
        .to_string();
        for ollama in [false, true] {
            let response = parse_response(&wire(&content, ollama), ollama, &request).unwrap();
            assert_eq!(response.version, request.version);
            assert_eq!(response.request_id, request.request_id);
            assert_eq!(response.message, "Prepared for review");
            assert_eq!(response.proposal.unwrap().operation, "suzaku.draft.replace");
        }
    }

    #[test]
    fn malformed_duplicate_authority_and_nontext_responses_never_fall_back() {
        let request = request(&AssistantPolicy::default());
        for content in [
            "plain text".into(),
            "```json\n{\"message\":\"hello\",\"proposal\":null}\n```".into(),
            r#"{"message":"one","message":"two","proposal":null}"#.into(),
            r#"{"message":"hello"}"#.into(),
            r#"{"message":"ok","proposal":["suzaku.draft.clear",{}]}"#.into(),
            r#"{"message":"ok","proposal":[{"operation":"suzaku.draft.clear","arguments":{}},{"operation":"suzaku.draft.clear","arguments":{}}]}"#.into(),
            r#"{"message":"hello","proposal":null,"request_id":71}"#.into(),
            r#"{"message":"hello","proposal":{"operation":"suzaku.draft.clear","arguments":{"revision":"1"}}}"#.into(),
            json!({"message":"hello","proposal":null,"grant":"suzaku.edit"}).to_string(),
            json!({"message":"x".repeat(MAX_REPLY_CHARS+1),"proposal":null}).to_string(),
            " ".repeat(MAX_ASSISTANT_RESPONSE_BYTES+1),
        ] {
            for ollama in [false,true] { assert!(parse_response(&wire(&content,ollama),ollama,&request).is_err()); }
        }
        let valid: Value = serde_json::from_str(&wire(&reply(), false)).unwrap();
        for replacement in [
            json!("length"),
            json!("tool_calls"),
            json!("unknown"),
            json!(1),
        ] {
            let mut value = valid.clone();
            value["choices"][0]["finish_reason"] = replacement;
            assert!(parse_response(&value.to_string(), false, &request).is_err());
        }
        for field in ["tool_calls", "function_call", "refusal", "audio"] {
            let mut value = valid.clone();
            value["choices"][0]["message"][field] = json!("untrusted");
            assert!(parse_response(&value.to_string(), false, &request).is_err());
        }
        let mut multiple = valid.clone();
        multiple["choices"]
            .as_array_mut()
            .unwrap()
            .push(valid["choices"][0].clone());
        assert!(parse_response(&multiple.to_string(), false, &request).is_err());
        let duplicate = format!("{{\"choices\":[],{}", &valid.to_string()[1..]);
        assert!(parse_response(&duplicate, false, &request).is_err());
        let mut incomplete: Value = serde_json::from_str(&wire(&reply(), true)).unwrap();
        incomplete["done"] = json!(false);
        assert!(parse_response(&incomplete.to_string(), true, &request).is_err());
        assert!(parse_response(&" ".repeat(MAX_RESPONSE_BYTES + 1), false, &request).is_err());
    }

    #[test]
    fn loopback_http_sends_one_post_and_accepts_structured_chat_and_ollama() {
        for ollama in [false, true] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let endpoint = format!(
                "http://{}/{}",
                listener.local_addr().unwrap(),
                if ollama {
                    "api/chat"
                } else {
                    "v1/chat/completions"
                }
            );
            let configured = config(
                if ollama {
                    ModelProtocol::Ollama
                } else {
                    ModelProtocol::ChatCompletionsReasoning
                },
                &endpoint,
            );
            let provider = HttpAssistantProvider::new(configured.clone()).unwrap();
            let (seen, received) = mpsc::channel();
            let fixture = thread::spawn(move || {
                let (mut stream, _) = test_server::accept(&listener);
                seen.send(test_server::read_request(&mut stream).unwrap())
                    .unwrap();
                test_server::respond(&mut stream, "200 OK", &wire(&reply(), ollama)).unwrap();
            });
            let mut session = AssistantSession::new(configured).unwrap();
            let task = session.begin("only explicit text").unwrap();
            let response = session.finish(task.run(&provider)).unwrap();
            assert_eq!(response.message, "Synthetic response");
            let wire = received.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(wire.starts_with("POST "));
            let body: Value = serde_json::from_str(wire.split_once("\r\n\r\n").unwrap().1).unwrap();
            assert_eq!(body["messages"][1]["content"], "only explicit text");
            assert!(!wire.contains("Authorization:"));
            fixture.join().unwrap();
        }
    }

    #[test]
    fn malformed_http_reply_and_http_status_are_redacted_and_never_retried() {
        for (status, body, expected) in [
            (
                "200 OK",
                wire("SYNTHETIC_PRIVATE_BAD_RESPONSE", false),
                AssistantError::InvalidResponse,
            ),
            (
                "401 Unauthorized",
                "SYNTHETIC_PRIVATE_SERVER_ERROR".into(),
                AssistantError::AccessDenied,
            ),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let server = listener.try_clone().unwrap();
            let endpoint = format!("http://{}/chat/completions", listener.local_addr().unwrap());
            let configured = config(ModelProtocol::OpenAiCompatible, &endpoint);
            let provider = HttpAssistantProvider::new(configured.clone()).unwrap();
            let fixture = thread::spawn(move || {
                let (mut stream, _) = test_server::accept(&server);
                test_server::read_request(&mut stream).unwrap();
                test_server::respond(&mut stream, status, &body).unwrap();
            });
            let mut session = AssistantSession::new(configured).unwrap();
            let task = session.begin("synthetic user text").unwrap();
            let error = session.finish(task.run(&provider)).err().unwrap();
            assert_eq!(error, expected);
            assert!(!error.to_string().contains("SYNTHETIC_PRIVATE"));
            assert!(session.history().is_empty());
            fixture.join().unwrap();
            listener.set_nonblocking(true).unwrap();
            assert_eq!(
                listener.accept().err().unwrap().kind(),
                std::io::ErrorKind::WouldBlock
            );
        }
    }

    #[test]
    fn transport_errors_preserve_actionable_codes_without_server_or_credential_contents() {
        for (error, expected) in [
            (
                PredictionError::MissingCredentials,
                AssistantError::CredentialsMissing,
            ),
            (
                PredictionError::HttpStatus(401),
                AssistantError::AccessDenied,
            ),
            (
                PredictionError::HttpStatus(403),
                AssistantError::AccessDenied,
            ),
            (
                PredictionError::HttpStatus(402),
                AssistantError::QuotaExceeded,
            ),
            (
                PredictionError::HttpStatus(429),
                AssistantError::RateLimited,
            ),
            (
                PredictionError::HttpStatus(503),
                AssistantError::ProviderUnavailable,
            ),
            (
                PredictionError::ResponseTooLarge,
                AssistantError::InvalidResponse,
            ),
        ] {
            assert_eq!(transport_error(error), expected);
        }
    }

    struct ObservingProvider {
        inner: HttpAssistantProvider,
        observed: mpsc::Sender<Result<(), AssistantError>>,
    }
    impl AssistantProvider for ObservingProvider {
        fn connection(&self) -> &ModelConnection {
            self.inner.connection()
        }
        fn respond(
            &self,
            request: &AssistantRequest,
            cancellation: &AssistantCancellation,
        ) -> Result<AssistantResponse, AssistantError> {
            let result = self.inner.respond(request, cancellation);
            self.observed
                .send(result.as_ref().map(|_| ()).map_err(|error| *error))
                .unwrap();
            result
        }
    }

    #[test]
    fn original_deadline_and_cancellation_interrupt_a_waiting_http_response() {
        for cancel in [false, true] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let endpoint = format!("http://{}/chat/completions", listener.local_addr().unwrap());
            let mut configured = config(ModelProtocol::OpenAiCompatible, &endpoint);
            configured.policy.timeout_ms = if cancel { 1000 } else { 100 };
            let (accepted, seen) = mpsc::channel();
            let (release, wait) = mpsc::channel();
            let fixture = thread::spawn(move || {
                let (mut stream, _) = test_server::accept(&listener);
                test_server::read_request(&mut stream).unwrap();
                accepted.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(2)).unwrap();
                let _ = test_server::respond(&mut stream, "200 OK", &wire(&reply(), false));
            });
            let (observed, result) = mpsc::channel();
            let provider = Arc::new(ObservingProvider {
                inner: HttpAssistantProvider::new(configured.clone()).unwrap(),
                observed,
            });
            let mut session = AssistantSession::new(configured).unwrap();
            let task = session.begin("synthetic slow request").unwrap();
            let started = Instant::now();
            let worker = thread::spawn(move || task.run(provider.as_ref()));
            seen.recv_timeout(Duration::from_secs(2)).unwrap();
            if cancel {
                session.cancel();
            }
            let expected = if cancel {
                AssistantError::Cancelled
            } else {
                AssistantError::Timeout
            };
            assert_eq!(
                result.recv_timeout(Duration::from_secs(1)).unwrap(),
                Err(expected)
            );
            let completion = worker.join().unwrap();
            assert!(started.elapsed() < Duration::from_secs(1));
            assert!(matches!(
                session.finish(completion),
                Err(AssistantError::StaleResult | AssistantError::Timeout)
            ));
            assert!(session.history().is_empty());
            release.send(()).unwrap();
            fixture.join().unwrap();
        }
    }
}
