//! Restricted set of reviewable keyboard operations. The local command parser
//! and online replies share Lese's registry and the same argument validation.
//! Neither can read a connected editor or authorize a write.
use super::{
    AssistantConfig, AssistantError, AssistantMessage, AssistantPolicy, AssistantProposal,
    AssistantRequest, AssistantResponse, AssistantRole, MAX_REPLY_CHARS, PROTOCOL_VERSION,
    operations::available_operations,
};
use crate::leselang::registry::{self, OperationId};
use serde_json::json;

use OperationId::{
    CandidatesPageNext, CandidatesPagePrevious, CompletionTune, DraftAppend, DraftClear,
    DraftReplace, InputLanguageSet,
};

fn action(id: OperationId) -> Option<&'static str> {
    match id {
        DraftAppend => Some("append"),
        DraftReplace => Some("replace"),
        DraftClear => Some("clear"),
        CandidatesPageNext => Some("next"),
        CandidatesPagePrevious => Some("previous"),
        InputLanguageSet => Some("language"),
        CompletionTune => Some("tune"),
        _ => None,
    }
}

fn keyboard_operations() -> impl Iterator<Item = &'static registry::OperationSpec> {
    available_operations()
        .chain(std::iter::once(&registry::KEYBOARD_TUNE))
        .filter(|spec| action(spec.id).is_some())
}

pub(crate) fn instruction() -> String {
    let shapes: Vec<_> = keyboard_operations()
        .map(|spec| {
            let fields = match spec.id {
                DraftAppend | DraftReplace => {
                    json!({"text":"literal, 1 to 256 characters, no controls"})
                }
                InputLanguageSet => json!({"language":["en","zh-Hans","ja"]}),
                CompletionTune => json!({"level":registry::KEYBOARD_LEVELS}),
                _ => json!({}),
            };
            json!({"operation":spec.name,"arguments":fields})
        })
        .collect();
    format!(
        "You are Suzaku's keyboard assistant. Reply in the user's language. You only see the explicit chat, never the input field, draft or clipboard. Return one JSON object with exactly message (nonempty string, at most {MAX_REPLY_CHARS} characters) and proposal (null unless specifically asked to change the keyboard). For writing requests give the text in message. Any proposal needs separate review. For an explicit request to tune typing, quick favors speed, balanced is the everyday level, and deep gives long continuations more time. One level applies to future typing until changed. No automation rules, service changes or new access. Never claim execution, submit, or invent a target, revision, grant or extra field. Allowed proposals, with arrays marking alternatives: {}",
        json!(shapes)
    )
}

pub(crate) fn validate(
    response: &AssistantResponse,
    request: &AssistantRequest,
) -> Result<(), AssistantError> {
    response.validate_with(request, |p| review(p).map(|_| ()))
}

fn review(proposal: &AssistantProposal) -> Result<[String; 2], AssistantError> {
    if proposal.operation == registry::KEYBOARD_TUNE.name {
        proposal.validate_arguments(&registry::KEYBOARD_TUNE)?;
        let level = proposal.arguments["level"]
            .as_str()
            .filter(|level| registry::KEYBOARD_LEVELS.contains(level))
            .ok_or(AssistantError::InvalidProposal)?;
        return Ok(["tune".into(), level.into()]);
    }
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
            ("/tune", level) => (CompletionTune, json!({"level": level})),
            _ => return None,
        },
    };
    let spec = keyboard_operations().find(|spec| spec.id == id)?;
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
) -> Result<(AssistantConfig, Option<&'static str>), AssistantError> {
    let profile = crate::model::mobile::connection(endpoint, model, protocol)
        .map_err(|_| AssistantError::InvalidConfiguration)?;
    let config = AssistantConfig {
        enabled: true,
        cloud_consent: true,
        connection: Some(profile.identity),
        policy: AssistantPolicy {
            max_tokens: profile.chat_tokens,
            ..Default::default()
        },
    };
    config.validate()?;
    Ok((config, profile.effort))
}

pub(crate) fn request(
    id: u64,
    messages: Vec<String>,
    policy: &AssistantPolicy,
) -> Result<AssistantRequest, AssistantError> {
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
        policy: policy.clone(),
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
    fn tiers_are_keyboard_only_and_never_authorize_or_select_a_service() {
        let op = registry::KEYBOARD_TUNE.name;
        assert!(registry::find(op).is_none());
        assert!(instruction().contains(op));
        let request =
            request(3, vec!["Faster typing".into()], &AssistantPolicy::default()).unwrap();
        let response = |args| AssistantResponse {
            version: PROTOCOL_VERSION,
            request_id: 3,
            message: "Review this change".into(),
            proposal: Some(AssistantProposal {
                operation: op.into(),
                arguments: args,
            }),
        };
        for level in ["quick", "balanced", "deep"] {
            assert_eq!(local(&format!("/tune {level}")).unwrap(), ["tune", level]);
            let proposal = response(json!({"level":level}));
            assert_eq!(
                proposal.validate_for(&request),
                Err(AssistantError::InvalidProposal)
            );
            validate(&proposal, &request).unwrap();
            assert_eq!(
                reply(proposal).unwrap(),
                ["ok", "Review this change", "tune", level]
            );
        }
        for args in [
            json!({}),
            json!({"level":1}),
            json!({"level":"deep "}),
            json!({"level":"deep","revision":"0"}),
            json!({"level":"quick","automatic":true}),
            json!({"level":"quick","model":"other"}),
            json!({"level":"deep","slot":1}),
            json!({"level":"deep","endpoint":"https://fixture.invalid"}),
        ] {
            let proposal = response(args);
            assert_eq!(
                validate(&proposal, &request),
                Err(AssistantError::InvalidProposal)
            );
            assert_eq!(reply(proposal), Err(AssistantError::InvalidProposal));
        }
        for cmd in [
            "/tune",
            "/tune low",
            "/tune deep auto",
            "/tune deep\n/clear",
        ] {
            assert!(local(cmd).is_none());
        }
        let mut stale = response(json!({"level":"quick"}));
        stale.request_id += 1;
        assert_eq!(
            validate(&stale, &request),
            Err(AssistantError::InvalidResponse)
        );
    }

    #[test]
    fn explicit_history_and_identity_are_checked_before_io() {
        for bad in [
            vec![" /draft".into()],
            vec!["test".into(); 2],
            vec!["test".into(); 7],
        ] {
            assert!(request(1, bad, &AssistantPolicy::default()).is_err());
        }
        let config =
            |endpoint: &str| config(endpoint.into(), "synthetic".into(), "openai-compatible");
        assert!(config("http://127.0.0.1:3001/chat").is_err());
        let (config, effort) = config("https://example.invalid/v1/chat/completions").unwrap();
        let request = request(
            1,
            vec!["hello".into(), "你好".into(), "日本語".into()],
            &config.policy,
        )
        .unwrap();
        let cancel = AssistantCancellation::start(&config.policy).unwrap();
        let provider = HttpAssistantProvider::new(config).unwrap();
        cancel.cancel();
        assert!(matches!(
            provider.respond_mobile(&request, &cancel, b"synthetic", effort),
            Err(AssistantError::Cancelled)
        ));
    }
}
