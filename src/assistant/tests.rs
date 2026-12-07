use super::*;
use crate::ime::{CommitOptions, EngineConfig, XRTabletImeEngine};
use crate::model::{ModelProtocol, ModelProviderConfig};
use serde_json::json;
use std::sync::Mutex;

type Reply = dyn Fn(&AssistantRequest, &AssistantCancellation) -> Result<AssistantResponse, AssistantError>
    + Send
    + Sync;

struct SyntheticProvider {
    connection: ModelConnection,
    requests: Mutex<Vec<AssistantRequest>>,
    reply: Box<Reply>,
}

impl SyntheticProvider {
    fn new(
        connection: ModelConnection,
        reply: impl Fn(
            &AssistantRequest,
            &AssistantCancellation,
        ) -> Result<AssistantResponse, AssistantError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            connection,
            requests: Mutex::new(vec![]),
            reply: Box::new(reply),
        }
    }

    fn answering(connection: ModelConnection, text: impl Into<String>) -> Self {
        let text = text.into();
        Self::new(connection, move |request, _| Ok(response(request, &text)))
    }

    fn calls(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

impl AssistantProvider for SyntheticProvider {
    fn connection(&self) -> &ModelConnection {
        &self.connection
    }

    fn respond(
        &self,
        request: &AssistantRequest,
        cancellation: &AssistantCancellation,
    ) -> Result<AssistantResponse, AssistantError> {
        self.requests.lock().unwrap().push(request.clone());
        (self.reply)(request, cancellation)
    }
}

fn local_config() -> AssistantConfig {
    AssistantConfig {
        enabled: true,
        connection: Some(ModelConnection::from(&ModelProviderConfig::default())),
        ..Default::default()
    }
}

fn cloud_config() -> AssistantConfig {
    AssistantConfig {
        enabled: true,
        cloud_consent: true,
        connection: Some(ModelConnection {
            scope: ModelScope::Cloud,
            protocol: ModelProtocol::ChatCompletions,
            endpoint: "https://assistant.example/v1/chat/completions".into(),
            model: "synthetic-model".into(),
            api_key_env: Some("SUZAKU_ASSISTANT_SYNTHETIC_KEY".into()),
        }),
        ..Default::default()
    }
}

fn session() -> AssistantSession {
    AssistantSession::new(local_config()).unwrap()
}

fn response(request: &AssistantRequest, message: &str) -> AssistantResponse {
    AssistantResponse {
        version: PROTOCOL_VERSION,
        request_id: request.request_id,
        message: message.into(),
        proposal: None,
    }
}

fn answer(session: &mut AssistantSession, user: &str, reply: &str) -> AssistantResponse {
    let provider =
        SyntheticProvider::answering(session.config().connection.as_ref().unwrap().clone(), reply);
    let task = session.begin(user).unwrap();
    session.finish(task.run(&provider)).unwrap()
}

fn duplicate(completion: &AssistantCompletion) -> AssistantCompletion {
    AssistantCompletion {
        cancellation: completion.cancellation.clone(),
        result: completion.result.clone(),
    }
}

fn replace_deadline(
    session: &mut AssistantSession,
    task: &mut AssistantTask,
    deadline: Instant,
) -> AssistantCancellation {
    let cancellation = AssistantCancellation(Arc::new(Lease {
        cancelled: PredictionCancellation::default(),
        deadline,
    }));
    task.cancellation = cancellation.clone();
    session.pending.as_mut().unwrap().cancellation = cancellation.clone();
    cancellation
}

#[test]
fn disabled_and_unconsented_cloud_sessions_cannot_begin_a_task() {
    let mut disabled = AssistantSession::new(AssistantConfig::default()).unwrap();
    assert!(matches!(
        disabled.begin("hello"),
        Err(AssistantError::Disabled)
    ));
    assert!(!disabled.is_pending());
    assert!(disabled.history().is_empty());

    let mut config = cloud_config();
    config.cloud_consent = false;
    let mut cloud = AssistantSession::new(config).unwrap();
    assert!(matches!(
        cloud.begin("hello"),
        Err(AssistantError::CloudConsentRequired)
    ));
    assert!(!cloud.is_pending());
    assert!(cloud.history().is_empty());
}

#[test]
fn successful_turns_are_accepted_only_at_finish_and_preserve_conversation_order() {
    let mut session = session();
    let provider = SyntheticProvider::answering(local_config().connection.unwrap(), "first answer");
    let first = session.begin("first question").unwrap();
    assert!(session.is_pending());
    assert!(session.history().is_empty());
    let completion = first.run(&provider);
    assert!(session.history().is_empty());
    assert_eq!(session.finish(completion).unwrap().message, "first answer");
    assert!(!session.is_pending());
    assert_eq!(session.history().len(), 2);

    let second = session.begin("second question").unwrap();
    assert_eq!(second.request.request_id, 2);
    assert_eq!(second.request.messages.len(), 3);
    assert!(second.request.messages[0].role == AssistantRole::User);
    assert!(second.request.messages[1].role == AssistantRole::Assistant);
    assert!(second.request.messages[2].role == AssistantRole::User);
    assert_eq!(second.request.messages[0].text, "first question");
    assert_eq!(second.request.messages[1].text, "first answer");
    assert_eq!(second.request.messages[2].text, "second question");
    session.finish(second.run(&provider)).unwrap();
    assert_eq!(session.history().len(), 4);
    assert_eq!(provider.calls(), 2);
}

#[test]
fn maximum_scalar_reply_remains_valid_context_for_the_next_user_turn() {
    let mut session = session();
    let reply = "界".repeat(MAX_REPLY_CHARS);
    answer(&mut session, "first", &reply);
    let task = session.begin("follow up").unwrap();
    assert_eq!(task.request.messages[1].text, reply);
    assert!(task.request.validate().is_ok());

    let mut wrong_role = task.request.clone();
    wrong_role.messages[0].text = "界".repeat(MAX_MESSAGE_CHARS + 1);
    assert!(matches!(
        wrong_role.validate(),
        Err(AssistantError::InvalidRequest)
    ));
    let mut too_long_reply = task.request.clone();
    too_long_reply.messages[1].text = "界".repeat(MAX_REPLY_CHARS + 1);
    assert!(matches!(
        too_long_reply.validate(),
        Err(AssistantError::InvalidRequest)
    ));
    let provider = SyntheticProvider::answering(local_config().connection.unwrap(), "still works");
    session.finish(task.run(&provider)).unwrap();
    assert_eq!(session.history()[3].text, "still works");
}

#[test]
fn requests_contain_only_explicit_assistant_text_and_never_ime_state() {
    let mut engine = XRTabletImeEngine::new(EngineConfig::default());
    engine.seed("private-ime-committed-text");
    assert!(engine.commit(CommitOptions { force: true }).ok);
    let before = engine.seed("private-ime-current-draft");
    assert!(!before.committed_text.is_empty());
    assert!(!before.seed_text.is_empty());

    let mut session = session();
    let provider =
        SyntheticProvider::answering(local_config().connection.unwrap(), "explicit answer");
    let task = session.begin("explicit assistant question").unwrap();
    session.finish(task.run(&provider)).unwrap();
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].messages.len(), 1);
    assert_eq!(requests[0].messages[0].text, "explicit assistant question");
    assert!(requests[0].messages[0].role == AssistantRole::User);
    assert_eq!(engine.snapshot(), before);
}

#[test]
fn same_connection_and_request_number_do_not_allow_cross_session_results_or_replays() {
    let mut first = session();
    let mut second = session();
    let provider = SyntheticProvider::answering(local_config().connection.unwrap(), "answer");
    let first_task = first.begin("first session").unwrap();
    let second_task = second.begin("second session").unwrap();
    assert_eq!(
        first_task.request.request_id,
        second_task.request.request_id
    );
    let first_completion = first_task.run(&provider);
    assert!(matches!(
        second.finish(duplicate(&first_completion)),
        Err(AssistantError::StaleResult)
    ));
    assert!(second.is_pending());
    assert!(second.history().is_empty());
    first.finish(duplicate(&first_completion)).unwrap();
    assert!(matches!(
        first.finish(duplicate(&first_completion)),
        Err(AssistantError::StaleResult)
    ));
    let new_task = first.begin("new first-session question").unwrap();
    assert!(matches!(
        first.finish(first_completion),
        Err(AssistantError::StaleResult)
    ));
    assert!(first.is_pending());
    first.finish(new_task.run(&provider)).unwrap();
    second.finish(second_task.run(&provider)).unwrap();
    assert_eq!(second.history()[0].text, "second session");
}

#[test]
fn busy_and_invalid_input_never_replace_the_original_pending_task() {
    let mut session = session();
    for invalid in [String::new(), " \t\n".into(), "\0".into(), "x".repeat(1025)] {
        assert!(matches!(
            session.begin(&invalid),
            Err(AssistantError::InvalidRequest)
        ));
        assert!(!session.is_pending());
        assert_eq!(session.next_request, 0);
    }
    let task = session.begin("original").unwrap();
    let token = task.cancellation.clone();
    assert!(matches!(
        session.begin("replacement"),
        Err(AssistantError::Busy)
    ));
    assert!(matches!(session.begin(""), Err(AssistantError::Busy)));
    assert!(Arc::ptr_eq(
        &token.0,
        &session.pending.as_ref().unwrap().cancellation.0
    ));
    assert_eq!(session.next_request, 1);
    let provider =
        SyntheticProvider::answering(local_config().connection.unwrap(), "original answer");
    session.finish(task.run(&provider)).unwrap();
    assert_eq!(session.history()[0].text, "original");
}

#[test]
fn cancel_keeps_accepted_history_and_late_success_or_failure_cannot_clear_new_pending() {
    for failure in [false, true] {
        let mut session = session();
        answer(&mut session, "accepted question", "accepted answer");
        let original_history = session.history().to_vec();
        let provider =
            SyntheticProvider::new(local_config().connection.unwrap(), move |request, _| {
                if failure {
                    Err(AssistantError::ProviderUnavailable)
                } else {
                    Ok(response(request, "late"))
                }
            });
        let task = session.begin("cancelled question").unwrap();
        let token = task.cancellation.clone();
        let completion = task.run(&provider);
        session.cancel();
        assert!(matches!(token.check(), Err(AssistantError::Cancelled)));
        assert!(session.history() == original_history);
        let replacement = session.begin("replacement").unwrap();
        assert!(matches!(
            session.finish(completion),
            Err(AssistantError::StaleResult)
        ));
        assert!(session.is_pending());
        let provider =
            SyntheticProvider::answering(local_config().connection.unwrap(), "new answer");
        session.finish(replacement.run(&provider)).unwrap();
        assert_eq!(session.history().len(), 4);
        assert_eq!(session.history()[2].text, "replacement");
    }
}

#[test]
fn clear_removes_history_and_late_success_or_failure_cannot_clear_new_pending() {
    for failure in [false, true] {
        let mut session = session();
        answer(&mut session, "old question", "old answer");
        let provider =
            SyntheticProvider::new(local_config().connection.unwrap(), move |request, _| {
                if failure {
                    Err(AssistantError::ProviderUnavailable)
                } else {
                    Ok(response(request, "late"))
                }
            });
        let completion = session.begin("cleared question").unwrap().run(&provider);
        session.clear();
        assert!(session.history().is_empty());
        assert!(!session.is_pending());
        let replacement = session.begin("fresh question").unwrap();
        assert_eq!(replacement.request.messages.len(), 1);
        assert!(matches!(
            session.finish(completion),
            Err(AssistantError::StaleResult)
        ));
        assert!(session.is_pending());
        let provider =
            SyntheticProvider::answering(local_config().connection.unwrap(), "fresh answer");
        session.finish(replacement.run(&provider)).unwrap();
        assert_eq!(session.history().len(), 2);
        assert_eq!(session.history()[0].text, "fresh question");
    }
}

#[test]
fn dropping_the_session_cancels_queued_work_and_invalidates_completed_work() {
    let provider = SyntheticProvider::answering(local_config().connection.unwrap(), "late");
    let mut dropped = session();
    let task = dropped.begin("queued").unwrap();
    let token = task.cancellation.clone();
    drop(dropped);
    assert!(matches!(token.check(), Err(AssistantError::Cancelled)));
    assert!(matches!(
        task.run(&provider).result,
        Err(AssistantError::Cancelled)
    ));
    assert_eq!(provider.calls(), 0);

    for failure in [false, true] {
        let late_provider =
            SyntheticProvider::new(local_config().connection.unwrap(), move |request, _| {
                if failure {
                    Err(AssistantError::ProviderUnavailable)
                } else {
                    Ok(response(request, "late success"))
                }
            });
        let mut dropped = session();
        let completion = dropped
            .begin("already returned")
            .unwrap()
            .run(&late_provider);
        drop(dropped);
        assert!(matches!(
            completion.cancellation.check(),
            Err(AssistantError::Cancelled)
        ));
        let mut replacement = session();
        let replacement_task = replacement.begin("new session").unwrap();
        assert!(matches!(
            replacement.finish(completion),
            Err(AssistantError::StaleResult)
        ));
        assert!(replacement.is_pending());
        replacement.finish(replacement_task.run(&provider)).unwrap();
    }
}

#[test]
fn every_configuration_change_invalidates_success_and_failure_without_touching_new_work() {
    for change in ["enabled", "consent", "connection", "policy"] {
        for failure in [false, true] {
            let mut session = AssistantSession::new(cloud_config()).unwrap();
            answer(&mut session, "old accepted", "old answer");
            let connection = session.config().connection.as_ref().unwrap().clone();
            let provider = SyntheticProvider::new(connection, move |request, _| {
                if failure {
                    Err(AssistantError::ProviderUnavailable)
                } else {
                    Ok(response(request, "late"))
                }
            });
            let task = session.begin("old pending").unwrap();
            let token = task.cancellation.clone();
            let completion = task.run(&provider);
            let mut config = session.config().clone();
            match change {
                "enabled" => config.enabled = false,
                "consent" => config.cloud_consent = false,
                "connection" => config.connection.as_mut().unwrap().model = "another-model".into(),
                "policy" => config.policy.max_tokens += 1,
                _ => unreachable!(),
            }
            session.set_config(config).unwrap();
            assert!(matches!(token.check(), Err(AssistantError::Cancelled)));
            assert!(session.history().is_empty());
            assert!(!session.is_pending());
            if change == "connection" {
                assert!(!session.config().cloud_consent);
                assert!(matches!(
                    session.begin("needs new consent"),
                    Err(AssistantError::CloudConsentRequired)
                ));
            }
            let mut config = session.config().clone();
            config.enabled = true;
            config.cloud_consent = true;
            session.set_config(config).unwrap();
            let replacement = session.begin("new pending").unwrap();
            assert!(matches!(
                session.finish(completion),
                Err(AssistantError::StaleResult)
            ));
            assert!(session.is_pending());
            let provider = SyntheticProvider::answering(
                session.config().connection.as_ref().unwrap().clone(),
                "new answer",
            );
            session.finish(replacement.run(&provider)).unwrap();
            assert_eq!(session.history().len(), 2);
            assert_eq!(session.history()[0].text, "new pending");
        }
    }
}

#[test]
fn unchanged_or_invalid_configuration_preserves_history_pending_and_consent() {
    let mut session = AssistantSession::new(cloud_config()).unwrap();
    answer(&mut session, "accepted", "answer");
    let task = session.begin("pending").unwrap();
    let token = task.cancellation.clone();
    let original = session.config().clone();
    let history = session.history().to_vec();
    session.set_config(original.clone()).unwrap();
    assert!(token.check().is_ok());
    let mut invalid = original.clone();
    invalid.connection.as_mut().unwrap().endpoint = "http://remote.example/chat/completions".into();
    assert!(matches!(
        session.set_config(invalid),
        Err(AssistantError::InvalidConfiguration)
    ));
    assert!(session.config() == &original);
    assert!(session.history() == history);
    assert!(session.is_pending());
    assert!(token.check().is_ok());
    let provider = SyntheticProvider::answering(original.connection.unwrap(), "accepted pending");
    session.finish(task.run(&provider)).unwrap();
}

#[test]
fn replacing_cloud_with_local_clears_old_consent_before_validating_the_new_configuration() {
    let mut session = AssistantSession::new(cloud_config()).unwrap();
    answer(&mut session, "old", "answer");
    let task = session.begin("old pending").unwrap();
    let mut replacement = session.config().clone();
    replacement.connection = local_config().connection;
    assert!(replacement.cloud_consent);
    session.set_config(replacement).unwrap();
    assert!(!session.config().cloud_consent);
    assert!(session.config().connection.as_ref().unwrap().scope == ModelScope::Local);
    assert!(session.history().is_empty());
    assert!(matches!(
        task.cancellation.check(),
        Err(AssistantError::Cancelled)
    ));
    answer(&mut session, "local question", "local answer");
    assert_eq!(session.history().len(), 2);
}

#[test]
fn provider_identity_mismatch_never_calls_respond_or_changes_accepted_history() {
    let mut session = session();
    answer(&mut session, "accepted", "answer");
    let history = session.history().to_vec();
    let mut other = local_config().connection.unwrap();
    other.model = "different-model".into();
    let provider = SyntheticProvider::answering(other, "must not be called");
    let task = session.begin("question").unwrap();
    assert!(matches!(
        session.finish(task.run(&provider)),
        Err(AssistantError::ProviderMismatch)
    ));
    assert_eq!(provider.calls(), 0);
    assert!(session.history() == history);
    assert!(!session.is_pending());
}

#[test]
fn invalid_responses_and_invalid_proposals_never_enter_accepted_history() {
    for invalid in [
        "version",
        "request_id",
        "empty",
        "control",
        "chars",
        "bytes",
        "proposal",
    ] {
        let mut session = session();
        answer(&mut session, "accepted", "answer");
        let history = session.history().to_vec();
        let provider =
            SyntheticProvider::new(local_config().connection.unwrap(), move |request, _| {
                let mut reply = response(request, "untrusted answer");
                match invalid {
                    "version" => reply.version += 1,
                    "request_id" => reply.request_id += 1,
                    "empty" => reply.message = " \n\t".into(),
                    "control" => reply.message = "hidden\0control".into(),
                    "chars" => reply.message = "x".repeat(MAX_REPLY_CHARS + 1),
                    "bytes" => reply.message = "界".repeat(MAX_REPLY_BYTES / 3 + 1),
                    "proposal" => {
                        reply.proposal = Some(AssistantProposal {
                            operation: "suzaku.commit".into(),
                            arguments: json!({}),
                        })
                    }
                    _ => unreachable!(),
                }
                Ok(reply)
            });
        let task = session.begin("rejected question").unwrap();
        let expected = if invalid == "proposal" {
            AssistantError::InvalidProposal
        } else {
            AssistantError::InvalidResponse
        };
        assert!(matches!(session.finish(task.run(&provider)), Err(error) if error == expected));
        assert!(session.history() == history);
        assert!(!session.is_pending());
    }
}

#[test]
fn response_json_rejects_duplicates_unknown_authority_fields_and_oversized_input() {
    let request = session().begin("question").unwrap().request;
    let valid = serde_json::to_value(response(&request, "answer")).unwrap();
    let raw = valid.to_string();
    let parsed = AssistantResponse::from_json(raw.as_bytes()).unwrap();
    assert!(parsed.validate_for(&request).is_ok());
    for field in [
        "grants",
        "capability",
        "host",
        "target",
        "revision",
        "receipt",
    ] {
        let mut unknown = valid.clone();
        unknown[field] = json!("untrusted");
        assert!(matches!(
            AssistantResponse::from_json(unknown.to_string().as_bytes()),
            Err(AssistantError::InvalidResponse)
        ));
    }
    for invalid in [
        raw.replacen('{', "{\"message\":\"duplicate\",", 1),
        raw.replacen('{', "{\"mess\\u0061ge\":\"duplicate\",", 1),
        "{\"version\":1,\"request_id\":1,\"message\":\"answer\",\"proposal\":{\"operation\":\"suzaku.draft.read\",\"arguments\":{\"host\":1,\"host\":2}}}".into(),
        "{\"version\":1,\"request_id\":1,\"message\":\"answer\",\"proposal\":{\"operation\":\"suzaku.draft.read\",\"arguments\":{},\"target\":\"native\"}}".into(),
    ] {
        assert!(matches!(AssistantResponse::from_json(invalid.as_bytes()), Err(AssistantError::InvalidResponse)));
    }
    let mut bounded = raw;
    bounded.push_str(&" ".repeat(MAX_RESPONSE_BYTES - bounded.len()));
    assert!(AssistantResponse::from_json(bounded.as_bytes()).is_ok());
    bounded.push(' ');
    assert!(matches!(
        AssistantResponse::from_json(bounded.as_bytes()),
        Err(AssistantError::InvalidResponse)
    ));
}

#[test]
fn proposals_accept_only_static_native_read_and_edit_shapes_without_execution() {
    let mut accepted = 0;
    for spec in registry::OPERATIONS {
        if !spec.native || !matches!(spec.capability, Capability::Read | Capability::Edit) {
            continue;
        }
        let arguments = spec
            .parameters
            .iter()
            .filter(|(name, _)| *name != "revision")
            .map(|(name, kind)| {
                (
                    (*name).to_owned(),
                    json!(if *kind == "integer" {
                        "0"
                    } else {
                        "draft text"
                    }),
                )
            })
            .collect::<serde_json::Map<String, Value>>();
        let proposal = AssistantProposal {
            operation: spec.name.into(),
            arguments: Value::Object(arguments),
        };
        assert!(proposal.validate().is_ok(), "{}", spec.name);
        assert!(proposal.arguments.get("revision").is_none());
        accepted += 1;
    }
    assert!(accepted >= 20);
    let mut session = session();
    let provider = SyntheticProvider::new(local_config().connection.unwrap(), |request, _| {
        let mut reply = response(request, "a proposal requires a separate decision");
        reply.proposal = Some(AssistantProposal {
            operation: "suzaku.draft.replace".into(),
            arguments: json!({"text":"proposed draft"}),
        });
        Ok(reply)
    });
    let task = session.begin("suggest an edit").unwrap();
    let reply = session.finish(task.run(&provider)).unwrap();
    assert_eq!(reply.proposal.unwrap().operation, "suzaku.draft.replace");
    assert_eq!(session.history().len(), 2);
}

#[test]
fn proposals_reject_authority_revision_commit_system_and_non_native_operations() {
    for operation in [
        "suzaku.commit",
        "suzaku.draft.commit",
        "system.exec",
        "system.shell",
        "suzaku.language.set",
        "suzaku.languages.list",
        "suzaku.prediction.status",
        "unknown.operation",
    ] {
        let arguments = if operation == "suzaku.language.set" {
            json!({"language":"en"})
        } else {
            json!({})
        };
        assert!(matches!(
            AssistantProposal {
                operation: operation.into(),
                arguments
            }
            .validate(),
            Err(AssistantError::InvalidProposal)
        ));
    }
    for field in ["revision", "capability", "grants", "host", "target"] {
        let mut arguments = json!({"text":"edit"});
        arguments[field] = json!("1");
        assert!(matches!(
            AssistantProposal {
                operation: "suzaku.draft.replace".into(),
                arguments
            }
            .validate(),
            Err(AssistantError::InvalidProposal)
        ));
    }
}

#[test]
fn proposal_arguments_require_canonical_integer_strings_and_bounded_draft_strings() {
    for index in [json!("0"), json!("1"), json!(u64::MAX.to_string())] {
        assert!(
            AssistantProposal {
                operation: "suzaku.candidates.select".into(),
                arguments: json!({"index":index})
            }
            .validate()
            .is_ok()
        );
    }
    for index in [
        json!(0),
        json!(1.0),
        json!("01"),
        json!("+1"),
        json!("-1"),
        json!(" 1"),
        json!("1 "),
        json!("1.0"),
        json!("18446744073709551616"),
        Value::Null,
    ] {
        assert!(matches!(
            AssistantProposal {
                operation: "suzaku.candidates.select".into(),
                arguments: json!({"index":index})
            }
            .validate(),
            Err(AssistantError::InvalidProposal)
        ));
    }
    let maximum = "𐀀".repeat(256);
    assert_eq!(maximum.len(), crate::leselang::MAX_DRAFT_BYTES);
    assert!(
        AssistantProposal {
            operation: "suzaku.draft.replace".into(),
            arguments: json!({"text":maximum})
        }
        .validate()
        .is_ok()
    );
    for text in [
        "x".repeat(257),
        "𐀀".repeat(257),
        "control\n".into(),
        "tab\t".into(),
    ] {
        assert!(matches!(
            AssistantProposal {
                operation: "suzaku.draft.replace".into(),
                arguments: json!({"text":text})
            }
            .validate(),
            Err(AssistantError::InvalidProposal)
        ));
    }
    for arguments in [
        json!([]),
        Value::Null,
        json!({}),
        json!({"text":1}),
        json!({"text":"edit","extra":"field"}),
    ] {
        assert!(matches!(
            AssistantProposal {
                operation: "suzaku.draft.replace".into(),
                arguments
            }
            .validate(),
            Err(AssistantError::InvalidProposal)
        ));
    }
}

#[test]
fn preparation_preserves_raw_integer_validation_but_fences_static_assistant_indices() {
    let mut indexed_operations = 0;
    for spec in registry::OPERATIONS.iter().filter(|spec| {
        spec.available_for(Target::Native)
            && matches!(spec.capability, Capability::Read | Capability::Edit)
            && spec.parameters.iter().any(|(name, _)| *name == "index")
    }) {
        indexed_operations += 1;
        for index in [0_u64, 31] {
            let data = json!({"index":index.to_string()});
            let proposal = AssistantProposal {
                operation: spec.name.into(),
                arguments: data.clone(),
            };
            assert!(proposal.validate().is_ok());
            let prepared = proposal.prepare().unwrap();
            assert_eq!(prepared.operation_id(), spec.id);
            assert_eq!(prepared.operation(), spec.name);
            assert_eq!(prepared.data_arguments(), data);
            assert!(prepared.data_arguments().get("revision").is_none());
            for revision in [0_u64, 73, u64::MAX] {
                let mut expected = data.clone();
                if spec.requires_revision() {
                    expected["revision"] = json!(revision.to_string());
                }
                assert_eq!(prepared.arguments(revision), expected);
            }
        }
        for index in [32_u64, u64::MAX] {
            let proposal = AssistantProposal {
                operation: spec.name.into(),
                arguments: json!({"index":index.to_string()}),
            };
            // Raw model data retains its existing canonical u64 contract.
            // Preparation adds the current assistant's static 32-entry bound.
            assert!(proposal.validate().is_ok());
            assert!(matches!(
                proposal.prepare(),
                Err(AssistantError::InvalidProposal)
            ));
        }
    }
    assert_eq!(indexed_operations, 8);
}

#[test]
fn unpreparable_model_indices_do_not_enter_history_and_the_session_can_recover() {
    for index in [32_u64, u64::MAX] {
        let mut session = session();
        answer(&mut session, "accepted question", "accepted answer");
        let history = session.history().to_vec();
        let provider =
            SyntheticProvider::new(local_config().connection.unwrap(), move |request, _| {
                let mut reply = response(request, "unpreparable synthetic proposal");
                reply.proposal = Some(AssistantProposal {
                    operation: "suzaku.candidates.select".into(),
                    arguments: json!({"index":index.to_string()}),
                });
                // Structural response validation remains distinct from the new
                // task-delivery preparation boundary, without a live target/grant.
                assert!(reply.validate_for(request).is_ok());
                Ok(reply)
            });
        let task = session.begin("rejected question").unwrap();
        assert!(matches!(
            session.finish(task.run(&provider)),
            Err(AssistantError::InvalidProposal)
        ));
        assert_eq!(provider.calls(), 1);
        assert!(session.history() == history);
        assert!(!session.is_pending());

        let recovery = SyntheticProvider::new(local_config().connection.unwrap(), |request, _| {
            let mut reply = response(request, "valid synthetic proposal");
            reply.proposal = Some(AssistantProposal {
                operation: "suzaku.candidates.select".into(),
                arguments: json!({"index":"31"}),
            });
            Ok(reply)
        });
        let task = session.begin("recovery question").unwrap();
        let accepted = session.finish(task.run(&recovery)).unwrap();
        assert_eq!(accepted.proposal.unwrap().arguments, json!({"index":"31"}));
        assert_eq!(recovery.calls(), 1);
        assert_eq!(session.history().len(), history.len() + 2);
        assert!(session.history()[..history.len()] == history);
        assert_eq!(session.history()[history.len()].text, "recovery question");
        assert_eq!(
            session.history()[history.len() + 1].text,
            "valid synthetic proposal"
        );
        assert!(!session.is_pending());
    }
}

#[test]
fn deadline_includes_queue_and_finish_waits_without_needing_a_sleep() {
    let provider = SyntheticProvider::answering(local_config().connection.unwrap(), "answer");
    let mut session = session();
    let mut queued = session.begin("queued question").unwrap();
    replace_deadline(
        &mut session,
        &mut queued,
        Instant::now() - Duration::from_millis(1),
    );
    assert!(matches!(
        session.finish(queued.run(&provider)),
        Err(AssistantError::Timeout)
    ));
    assert_eq!(provider.calls(), 0);
    assert!(!session.is_pending());
    assert!(session.history().is_empty());

    for result in [
        Ok(AssistantResponse {
            version: 1,
            request_id: 2,
            message: "late success".into(),
            proposal: None,
        }),
        Err(AssistantError::ProviderUnavailable),
    ] {
        let mut task = session.begin("finish was delayed").unwrap();
        let cancellation = replace_deadline(
            &mut session,
            &mut task,
            Instant::now() - Duration::from_millis(1),
        );
        let completion = AssistantCompletion {
            cancellation,
            result,
        };
        assert!(matches!(
            session.finish(completion),
            Err(AssistantError::Timeout)
        ));
        assert!(session.history().is_empty());
        assert!(!session.is_pending());
    }
}

#[test]
fn cancellation_or_deadline_after_provider_returns_discards_success_and_failure() {
    for failure in [false, true] {
        let mut session = session();
        let provider = SyntheticProvider::new(
            local_config().connection.unwrap(),
            move |request, cancellation| {
                cancellation.cancel();
                if failure {
                    Err(AssistantError::ProviderUnavailable)
                } else {
                    Ok(response(request, "late success"))
                }
            },
        );
        let task = session.begin("cancel while running").unwrap();
        assert!(matches!(
            session.finish(task.run(&provider)),
            Err(AssistantError::Cancelled)
        ));
        assert_eq!(provider.calls(), 1);
        assert!(session.history().is_empty());
        assert!(!session.is_pending());
    }

    for failure in [false, true] {
        let mut session = session();
        let provider = SyntheticProvider::new(
            local_config().connection.unwrap(),
            move |request, cancellation| {
                let remaining = cancellation
                    .0
                    .deadline
                    .saturating_duration_since(Instant::now());
                std::thread::sleep(remaining + Duration::from_millis(1));
                if failure {
                    Err(AssistantError::ProviderUnavailable)
                } else {
                    Ok(response(request, "returned after deadline"))
                }
            },
        );
        let mut task = session.begin("expire while running").unwrap();
        replace_deadline(
            &mut session,
            &mut task,
            Instant::now() + Duration::from_millis(10),
        );
        assert!(matches!(
            session.finish(task.run(&provider)),
            Err(AssistantError::Timeout)
        ));
        assert!(session.history().is_empty());
        assert!(!session.is_pending());
    }
}

#[test]
fn history_truncates_complete_turns_for_count_and_request_bytes_and_sequence_never_wraps() {
    let mut session = session();
    for turn in 0..12 {
        answer(
            &mut session,
            &format!("question {turn}"),
            &format!("answer {turn}"),
        );
        assert!(session.history().len() <= MAX_MESSAGES);
        assert_eq!(session.history().len() % 2, 0);
        for pair in session.history().chunks_exact(2) {
            assert!(pair[0].role == AssistantRole::User);
            assert!(pair[1].role == AssistantRole::Assistant);
            assert_eq!(
                pair[0].text.strip_prefix("question "),
                pair[1].text.strip_prefix("answer ")
            );
        }
    }
    assert_eq!(session.history().len(), MAX_MESSAGES);
    assert_eq!(session.history()[0].text, "question 4");
    session.clear();
    let question = "𐀀".repeat(MAX_MESSAGE_CHARS);
    let reply = "𐀀".repeat(MAX_REPLY_CHARS);
    for _ in 0..5 {
        let task = session.begin(&question).unwrap();
        assert!(task.request.messages.len() % 2 == 1);
        assert!(
            task.request
                .messages
                .iter()
                .map(|message| message.text.len())
                .sum::<usize>()
                <= MAX_CONTEXT_BYTES
        );
        assert!(task.request.validate().is_ok());
        let provider =
            SyntheticProvider::answering(local_config().connection.unwrap(), reply.clone());
        session.finish(task.run(&provider)).unwrap();
        assert!(session.history().len() <= MAX_MESSAGES);
    }
    assert_eq!(session.history().len(), 4);
    assert!(
        session
            .history()
            .iter()
            .map(|message| message.text.len())
            .sum::<usize>()
            > MAX_CONTEXT_BYTES
    );

    session.next_request = u64::MAX - 1;
    let last = session.begin("last request").unwrap();
    assert_eq!(last.request.request_id, u64::MAX);
    let provider = SyntheticProvider::answering(local_config().connection.unwrap(), "last answer");
    session.finish(last.run(&provider)).unwrap();
    let history = session.history().to_vec();
    assert!(matches!(
        session.begin("must not wrap"),
        Err(AssistantError::SequenceExhausted)
    ));
    assert_eq!(session.next_request, u64::MAX);
    assert!(!session.is_pending());
    assert!(session.history() == history);
}
