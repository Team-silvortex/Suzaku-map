//! Restricted set of reviewable keyboard operations. The local command parser
//! and online replies share Lese's registry and the same argument validation.
//! Neither can read a connected editor or authorize a write.
use super::{
    AssistantConfig, AssistantError, AssistantMessage, AssistantPolicy, AssistantProposal,
    AssistantRequest, AssistantResponse, AssistantRole, MAX_REPLY_CHARS, PROTOCOL_VERSION,
    operations::available_operations,
};
use crate::leselang::registry::{self, OperationId};
use crate::model::{ModelConnection, ModelProtocol, ModelScope};
use serde_json::json;

use OperationId::{
    CandidatesPageNext, CandidatesPagePrevious, DraftAppend, DraftClear, DraftReplace,
    InputLanguageSet,
};

fn action(id: OperationId) -> Option<&'static str> {
    match id {
        DraftAppend => Some("append"),
        DraftReplace => Some("replace"),
        DraftClear => Some("clear"),
        CandidatesPageNext => Some("next"),
        CandidatesPagePrevious => Some("previous"),
        InputLanguageSet => Some("language"),
        _ => None,
    }
}

pub(crate) fn instruction() -> String {
    let shapes: Vec<_> = available_operations()
        .filter_map(|spec| {
            action(spec.id)?;
            let fields = match spec.id {
                DraftAppend | DraftReplace => {
                    json!({"text":"literal, 1 to 256 characters, no controls"})
                }
                InputLanguageSet => json!({"language":["en","zh-Hans","ja"]}),
                _ => json!({}),
            };
            Some(json!({"operation":spec.name,"arguments":fields}))
        })
        .collect();
    format!(
        "You are Suzaku's keyboard assistant. Reply in the user's language. You only see the explicit chat, never the input field, draft or clipboard. Return one JSON object with exactly message (nonempty string, at most {MAX_REPLY_CHARS} characters) and proposal (null unless specifically asked to change the keyboard). For writing requests give the text in message. Any proposal needs separate review. Never claim execution, submit, or invent a target, revision, grant or extra field. Allowed proposals, with arrays marking alternatives: {}",
        json!(shapes)
    )
}

fn review(proposal: &AssistantProposal) -> Result<[String; 2], AssistantError> {
    let prepared = proposal.prepare()?;
    let id = prepared.operation_id();
    let operation = action(id).ok_or(AssistantError::InvalidProposal)?;
    let value = match id {
        DraftAppend | DraftReplace => proposal.arguments["text"]
            .as_str()
            .filter(|text| !text.trim().is_empty())
            .ok_or(AssistantError::InvalidProposal)?,
        InputLanguageSet => match proposal.arguments["language"].as_str() {
            Some("zh-Hans") => "zh",
            Some(code @ ("en" | "ja")) => code,
            _ => return Err(AssistantError::InvalidProposal),
        },
        _ => "",
    };
    Ok([operation.into(), value.into()])
}

pub(crate) fn local(input: &str) -> Option<[String; 2]> {
    let (id, arguments) = match input {
        "/page next" => (CandidatesPageNext, json!({})),
        "/page previous" => (CandidatesPagePrevious, json!({})),
        "/clear" => (DraftClear, json!({})),
        _ => match input.split_once(' ')? {
            ("/input", language) => (
                InputLanguageSet,
                json!({
                    "language":if language == "zh" { "zh-Hans" } else { language }
                }),
            ),
            ("/append", text) => (DraftAppend, json!({"text": text})),
            ("/replace", text) => (DraftReplace, json!({"text": text})),
            _ => return None,
        },
    };
    let spec = registry::OPERATIONS.iter().find(|spec| spec.id == id)?;
    review(&AssistantProposal {
        operation: spec.name.into(),
        arguments,
    })
    .ok()
}

pub(crate) fn config(
    endpoint: String,
    model: String,
    protocol: &str,
) -> Result<AssistantConfig, AssistantError> {
    let protocol = match protocol {
        "openai-compatible" => ModelProtocol::OpenAiCompatible,
        "chat-completions" => ModelProtocol::ChatCompletions,
        "chat-completions-low" => ModelProtocol::ChatCompletionsReasoning,
        _ => return Err(AssistantError::InvalidConfiguration),
    };
    let config = AssistantConfig {
        enabled: true,
        cloud_consent: true,
        connection: Some(ModelConnection {
            scope: ModelScope::Cloud,
            protocol,
            endpoint,
            model,
            api_key_env: None,
        }),
        ..Default::default()
    };
    config.validate()?;
    Ok(config)
}

pub(crate) fn request(id: u64, messages: Vec<String>) -> Result<AssistantRequest, AssistantError> {
    // Only two finished exchanges and an explicit new turn. Local commands
    // never become user messages, even for an adapter bypassing the UI.
    if messages.len() > 5
        || messages
            .iter()
            .step_by(2)
            .any(|m| m.trim_start().starts_with('/'))
    {
        return Err(AssistantError::InvalidRequest);
    }
    let request = AssistantRequest {
        version: PROTOCOL_VERSION,
        request_id: id,
        messages: messages
            .into_iter()
            .enumerate()
            .map(|(i, text)| AssistantMessage {
                role: if i % 2 == 0 {
                    AssistantRole::User
                } else {
                    AssistantRole::Assistant
                },
                text,
            })
            .collect(),
        policy: AssistantPolicy::default(),
    };
    request.validate()?;
    Ok(request)
}

pub(crate) fn reply(response: AssistantResponse) -> Result<Vec<String>, AssistantError> {
    let mut result = vec!["ok".into(), response.message];
    if let Some(proposal) = response.proposal {
        result.extend(review(&proposal)?);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assistant::AssistantCancellation;
    use crate::model::HttpAssistantProvider;

    #[test]
    fn only_reviewable_actions_are_advertised_or_prepared() {
        let prompt = instruction();
        for spec in available_operations() {
            assert_eq!(
                prompt.contains(&format!("\"{}\"", spec.name)),
                action(spec.id).is_some()
            );
        }
        for (cmd, op, arg) in [
            ("/input zh", "language", "zh"),
            ("/input ja", "language", "ja"),
            ("/append 終わり", "append", "終わり"),
            ("/replace hello", "replace", "hello"),
            ("/page previous", "previous", ""),
            ("/page next", "next", ""),
            ("/clear", "clear", ""),
        ] {
            assert_eq!(local(cmd).unwrap(), [op, arg]);
        }
        for cmd in [
            "/draft",
            "/replace ",
            "/clear now",
            "/input fr",
            "/append x\n/clear",
            "/adopt",
            " /clear",
        ] {
            assert!(local(cmd).is_none());
        }
        assert!(local(&format!("/append {}", "語".repeat(257))).is_none());
        let mut response = AssistantResponse {
            version: 1,
            request_id: 7,
            message: "/clear".into(),
            proposal: None,
        };
        assert_eq!(reply(response.clone()).unwrap(), ["ok", "/clear"]);
        response.proposal = Some(AssistantProposal {
            operation: "suzaku.draft.read".into(),
            arguments: json!({}),
        });
        assert_eq!(reply(response), Err(AssistantError::InvalidProposal));
    }

    #[test]
    fn explicit_history_and_identity_are_checked_before_io() {
        for bad in [
            vec![" /draft".into()],
            vec!["test".into(); 2],
            vec!["test".into(); 7],
        ] {
            assert!(request(1, bad).is_err());
        }
        let request = request(1, vec!["hello".into(), "你好".into(), "日本語".into()]).unwrap();
        let config =
            |endpoint: &str| config(endpoint.into(), "synthetic".into(), "openai-compatible");
        assert!(config("http://127.0.0.1:3001/chat").is_err());
        let config = config("https://example.invalid/v1/chat/completions").unwrap();
        let cancel = AssistantCancellation::start(&config.policy).unwrap();
        let provider = HttpAssistantProvider::new(config).unwrap();
        cancel.cancel();
        assert!(matches!(
            provider.respond_mobile(&request, &cancel, b"synthetic"),
            Err(AssistantError::Cancelled)
        ));
    }
}
