//! Restricted set of reviewable keyboard operations. The local command parser
//! and online replies share Lese's registry and the same argument validation.
//! Neither can read a connected editor or authorize a write.
use super::{
    AssistantConfig, AssistantError, AssistantMessage, AssistantPolicy, AssistantProposal,
    AssistantRequest, AssistantResponse, AssistantRole, MAX_REPLY_CHARS, PROTOCOL_VERSION,
    operations::{keyboard_action as action, keyboard_operations},
};
use crate::leselang::{
    keyboard::KeyboardSetting,
    registry::{self, OperationId},
};
use serde_json::json;

use OperationId::{
    CandidatesPageNext, CandidatesPagePrevious, CompletionTune, DraftAppend, DraftClear,
    DraftReplace, InputLanguageSet,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Surface {
    Keyboard,
    Settings,
}

pub(crate) fn instruction(surface: Surface) -> String {
    let purpose = match surface {
        Surface::Keyboard => {
            "For writing requests put the text in message. For typing speed, quick favors speed, balanced is the everyday level, deep gives long continuations more time."
        }
        Surface::Settings => {
            "This is the settings page. Help only with the listed keyboard preferences. Ask a short follow-up if a choice is missing. There is no editor."
        }
    };
    let shapes: Vec<_> = keyboard_operations()
        .filter(|spec| surface == Surface::Keyboard || matches!(spec.id, OperationId::Keyboard(_)))
        .map(|spec| {
            let fields = match spec.id {
                DraftAppend | DraftReplace => {
                    json!({"text":"literal, 1 to 256 characters, no controls"})
                }
                InputLanguageSet => json!({"language":["en","zh-Hans","ja"]}),
                CompletionTune => json!({"level":registry::KEYBOARD_LEVELS}),
                OperationId::Keyboard(setting) => setting.shape(),
                _ => json!({}),
            };
            json!({"operation":spec.name,"arguments":fields})
        })
        .collect();
    format!(
        "You are Suzaku's keyboard assistant. Reply in the user's language. {purpose} \
         You see only explicit chat turns. You cannot read the editor, saved settings or clipboard. \
         Return one JSON object with exactly message (nonempty string up to {MAX_REPLY_CHARS} characters) \
         and proposal. For questions, ambiguous choices or conflicting requests use null for proposal and \
         ask for clarification as needed. Never invent missing settings. Only propose explicit changes. \
         For one operation use one object from the catalog. Pick a single allowed string for each argument. \
         For 2 to 5 distinct suzaku.keyboard.* changes use an array of those objects in proposal, \
         one per preference. Never combine theme with day_night or mix preferences with other operations. \
         A correction replaces the pending plan. Include all requested changes that still apply. \
         For one-handed typing ask which side if unspecified. Use hand full for two hands, \
         auto_capitalization for sentence starts, theme system to resume \
         saved day/night colors and day_night for an explicit pair. Map 朱雀 to suzaku, 白虎 to baihu, \
         青龙 to qinglong and 玄武 to xuanwu. If only one day/night color is specified ask for the other. \
         All proposals await user review. Never claim execution, send text, request access or supply a \
         revision, grant, target, script or extra field. Catalog {}",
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
    let spec = keyboard_operations()
        .find(|op| op.name == proposal.operation)
        .ok_or(AssistantError::InvalidProposal)?;
    if let OperationId::Keyboard(setting) = spec.id {
        proposal.validate_arguments(spec)?;
        let value = setting
            .prepare(&proposal.arguments)
            .ok_or(AssistantError::InvalidProposal)?;
        return Ok([setting.command().into(), value]);
    }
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

/// Only the mobile wire accepts an ordered group, always in one completed
/// model reply. Emit no partial plan if any step fails. The desktop envelope
/// and the underlying scalar Lese operations keep their single-action format.
pub(crate) fn prepare_reply(
    surface: Surface,
    request: &AssistantRequest,
    message: String,
    raw: serde_json::Value,
) -> Result<Vec<String>, AssistantError> {
    let invalid = AssistantError::InvalidProposal;
    let mut response = AssistantResponse {
        version: request.version,
        request_id: request.request_id,
        message,
        proposal: None,
    };
    fn decode(value: serde_json::Value) -> Result<AssistantProposal, AssistantError> {
        // Struct deserializers can also accept positional arrays.
        if !value.is_object() {
            return Err(AssistantError::InvalidProposal);
        }
        serde_json::from_value(value).map_err(|_| AssistantError::InvalidProposal)
    }
    fn preference(p: &AssistantProposal) -> Result<KeyboardSetting, AssistantError> {
        match registry::find(&p.operation).map(|spec| spec.id) {
            Some(OperationId::Keyboard(k)) => Ok(k),
            _ => Err(AssistantError::InvalidProposal),
        }
    }

    if let serde_json::Value::Array(steps) = raw {
        if !(2..=5).contains(&steps.len()) {
            return Err(invalid);
        }
        validate(&response, request)?;
        let mut result = reply(response)?;
        result.push("settings".into());
        let mut seen = Vec::with_capacity(steps.len());
        for step in steps {
            let proposal = decode(step)?;
            let key = match preference(&proposal)? {
                KeyboardSetting::DayNight => KeyboardSetting::Theme,
                key => key,
            };
            if seen.contains(&key) {
                return Err(invalid);
            }
            seen.push(key);
            result.extend(review(&proposal)?);
        }
        Ok(result)
    } else {
        if !raw.is_null() {
            let proposal = decode(raw)?;
            if surface == Surface::Settings {
                preference(&proposal)?;
            }
            response.proposal = Some(proposal);
        }
        validate(&response, request)?;
        reply(response)
    }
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
            (verb, value) => {
                let verb = verb.strip_prefix('/')?;
                let op = keyboard_operations().find(|spec| action(spec.id) == Some(verb))?;
                let OperationId::Keyboard(setting) = op.id else {
                    return None;
                };
                (op.id, setting.parse(value)?)
            }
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
    use crate::assistant::operations::available_operations;
    use crate::model::HttpAssistantProvider;
    use serde_json::Value;

    #[test]
    fn one_confirmation_can_only_group_disjoint_keyboard_preferences() {
        use Surface::*;
        let r = request(
            42,
            vec!["右手，加数字行，关振动".into()],
            &AssistantPolicy::default(),
        )
        .unwrap();
        let check = |s, raw| prepare_reply(s, &r, "Review".into(), raw);
        let hand = json!({"operation":"suzaku.keyboard.hand","arguments":{"hand":"right"}});
        let numbers = json!({"operation":"suzaku.keyboard.number_row","arguments":{"state":"on"}});
        let vibration = json!({"operation":"suzaku.keyboard.haptics","arguments":{"state":"off"}});
        let caps =
            json!({"operation":"suzaku.keyboard.auto_capitalization","arguments":{"state":"off"}});
        let day = json!({"operation":"suzaku.keyboard.day_night","arguments":{"dark":"xuanwu","light":"baihu"}});
        let theme = json!({"operation":"suzaku.keyboard.theme","arguments":{"theme":"suzaku"}});
        let clear = json!({"operation":"suzaku.draft.clear","arguments":{}});
        let tune = json!({"operation":"suzaku.completion.tune","arguments":{"level":"quick"}});
        for surface in [Keyboard, Settings] {
            assert_eq!(check(surface, Value::Null).unwrap(), ["ok", "Review"]);
            assert_eq!(
                check(surface, hand.clone()).unwrap(),
                ["ok", "Review", "hand", "right"]
            );
            assert_eq!(
                check(surface, json!([hand, numbers, vibration])).unwrap(),
                [
                    "ok", "Review", "settings", "hand", "right", "numbers", "on", "haptics", "off"
                ]
            );
            assert_eq!(
                check(surface, json!([hand, numbers, vibration, caps, day])).unwrap(),
                [
                    "ok",
                    "Review",
                    "settings",
                    "hand",
                    "right",
                    "numbers",
                    "on",
                    "haptics",
                    "off",
                    "autocap",
                    "off",
                    "themes",
                    "baihu xuanwu"
                ]
            );
            for invalid in [
                json!([]),
                json!([hand]),
                json!([day, theme]),
                json!([theme, day]),
                json!([hand, hand]),
                json!([hand, numbers, vibration, caps, day, theme]),
                json!([numbers, clear]),
                json!([tune, hand]),
                json!([numbers, {}]),
                json!([hand, {"operation":"suzaku.keyboard.number_row","arguments":{"state":"on","revision":"1"}}]),
                json!([hand, {"operation":"suzaku.keyboard.haptics","arguments":{"state":"auto"}}]),
                json!([hand, ["suzaku.keyboard.number_row",{"state":"on"}]]),
                json!([numbers, {"operation":"suzaku.keyboard.hand","arguments":{"hand":"left"},"target":"local"}]),
            ] {
                assert_eq!(
                    check(surface, invalid),
                    Err(AssistantError::InvalidProposal)
                );
            }
        }
        let prompt = instruction(Settings);
        for spec in keyboard_operations() {
            assert_eq!(
                prompt.contains(spec.name),
                matches!(spec.id, OperationId::Keyboard(_))
            );
        }
        for action in [clear, tune] {
            assert!(check(Keyboard, action.clone()).is_ok());
            assert_eq!(
                check(Settings, action),
                Err(AssistantError::InvalidProposal)
            );
        }
    }

    #[test]
    fn only_reviewable_actions_are_advertised_or_prepared() {
        let prompt = instruction(Surface::Keyboard);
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
    fn keyboard_changes_share_one_schema_but_do_not_gain_desktop_authority() {
        let prompt = instruction(Surface::Keyboard);
        let request = request(9, vec!["keyboard".into()], &AssistantPolicy::default()).unwrap();
        let proposal = |operation: &str, arguments| AssistantResponse {
            version: PROTOCOL_VERSION,
            request_id: 9,
            message: "Review".into(),
            proposal: Some(AssistantProposal {
                operation: operation.into(),
                arguments,
            }),
        };
        let mut checked = 0;
        for spec in registry::OPERATIONS {
            let OperationId::Keyboard(setting) = spec.id else {
                continue;
            };
            assert!(prompt.contains(spec.name));
            let shape = setting.shape();
            let mut fixtures = vec![(json!({}), Vec::new())];
            for (field, _) in spec.parameters.iter().filter(|(key, _)| *key != "revision") {
                let mut next = vec![];
                for (args, values) in fixtures {
                    for choice in shape[*field].as_array().unwrap() {
                        let mut data = args.clone();
                        let mut parts = values.clone();
                        data[*field] = choice.clone();
                        parts.push(choice.as_str().unwrap());
                        next.push((data, parts));
                    }
                }
                fixtures = next;
            }
            for (args, parts) in fixtures {
                let action = setting.command();
                let text = parts.join(" ");
                let candidate = proposal(spec.name, args.clone());
                assert_eq!(
                    candidate.validate_for(&request),
                    Err(AssistantError::InvalidProposal)
                );
                validate(&candidate, &request).unwrap();
                assert_eq!(reply(candidate).unwrap(), ["ok", "Review", action, &text]);
                assert_eq!(
                    local(&format!("/{action} {text}")).unwrap(),
                    [action, &text]
                );
                for extra in ["revision", "endpoint", "model", "access", "level"] {
                    let mut invalid = args.clone();
                    invalid[extra] = json!("0");
                    assert!(validate(&proposal(spec.name, invalid), &request).is_err());
                }
                checked += 1;
            }
            for value in [Value::Null, json!(true), json!("wrong"), json!(0)] {
                let mut args = json!({});
                for (field, _) in spec.parameters.iter().filter(|(key, _)| *key != "revision") {
                    args[*field] = value.clone();
                }
                assert!(reply(proposal(spec.name, args)).is_err());
            }
        }
        assert_eq!(checked, 30);
        for bad in [
            "/hand",
            "/hand left ",
            "/numbers 1",
            "/haptics false",
            "/autocap on\n/clear",
            "/theme system dark",
            "/themes baihu",
            "/themes  baihu xuanwu",
            "/themes system xuanwu",
            "/themes baihu xuanwu on",
            "/input en off",
            "/page next on",
            "/keyboard send",
        ] {
            assert!(local(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn tiers_are_keyboard_only_and_never_authorize_or_select_a_service() {
        let op = registry::KEYBOARD_TUNE.name;
        assert!(registry::find(op).is_none());
        assert!(instruction(Surface::Keyboard).contains(op));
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
            provider.respond_mobile(&request, &cancel, b"synthetic", effort, Surface::Keyboard),
            Err(AssistantError::Cancelled)
        ));
    }
}
