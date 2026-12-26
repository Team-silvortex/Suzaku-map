//! Model-independent preparation of one application operation.
//!
//! Raw proposals retain their structural wire validation. Preparation additionally
//! checks the assistant's static, presentable shapes before conversation acceptance.
//! Neither stage grants authority, binds a target or observes application state.

use super::{AssistantError, AssistantProposal};
use crate::languages::{BuiltinLanguage, translation::TranslationLanguage};
use crate::leselang::registry::{self, Capability, OperationId, OperationSpec, Target};
use crate::prediction::PredictionOutput;
use serde_json::Value;

pub const MAX_PROPOSAL_TEXT_BYTES: usize = crate::leselang::MAX_DRAFT_BYTES;
pub const MAX_PROPOSAL_TEXT_SCALARS: usize = 256;
pub const MAX_PROPOSAL_CANDIDATES: u64 = crate::ime::companion::MAX_CANDIDATES as u64;

fn eligible(spec: &OperationSpec) -> bool {
    (spec.available_for(Target::Native)
        && matches!(spec.capability, Capability::Read | Capability::Edit))
        || (spec.available_for(Target::Settings)
            && matches!(
                (spec.id, spec.capability),
                (OperationId::CompletionRead, Capability::Read)
                    | (OperationId::CompletionSet, Capability::Completion)
                    | (OperationId::InputLanguageSet, Capability::Language)
                    | (OperationId::TranslationPrepare, Capability::Translation)
            ))
}

fn preparable(spec: &OperationSpec) -> bool {
    if spec.available_for(Target::Settings) {
        return eligible(spec)
            && matches!(
                (spec.id, spec.parameters),
                (OperationId::CompletionRead, [])
                    | (
                        OperationId::CompletionSet,
                        [("mode", "string"), ("revision", "integer")]
                    )
                    | (
                        OperationId::InputLanguageSet,
                        [("language", "string"), ("revision", "integer")]
                    )
                    | (
                        OperationId::TranslationPrepare,
                        [("target", "string"), ("revision", "integer")]
                    )
            );
    }
    eligible(spec)
        && matches!(
            spec.parameters,
            [] | [("revision", "integer")]
                | [("text", "string"), ("revision", "integer")]
                | [("index", "integer")]
                | [("index", "integer"), ("revision", "integer")]
        )
}

/// The provider's advertised proposals and the preparer's accepted shapes share
/// one projection of the operation registry. Future shapes fail closed here.
pub(crate) fn available_operations() -> impl Iterator<Item = &'static OperationSpec> {
    registry::OPERATIONS.iter().filter(|spec| preparable(spec))
}

/// The phone and desktop have different owners. A newly added desktop
/// operation cannot acquire a keyboard binding by sharing its capability.
pub(crate) fn keyboard_action(id: OperationId) -> Option<&'static str> {
    use OperationId::*;
    Some(match id {
        DraftAppend => "append",
        DraftReplace => "replace",
        DraftClear => "clear",
        CandidatesPageNext => "next",
        CandidatesPagePrevious => "previous",
        InputLanguageSet => "language",
        CompletionTune => "tune",
        Keyboard(setting) => setting.command(),
        _ => return None,
    })
}

pub(crate) fn keyboard_operations() -> impl Iterator<Item = &'static OperationSpec> {
    available_operations()
        .chain(std::iter::once(&registry::KEYBOARD_TUNE))
        .chain(
            registry::OPERATIONS
                .iter()
                .filter(|spec| matches!(spec.id, OperationId::Keyboard(_))),
        )
        .filter(|spec| keyboard_action(spec.id).is_some())
}

/// The wire schema, prompt and validator must advertise the same exact IDs.
pub(crate) fn argument_choices(name: &str) -> Option<Vec<&'static str>> {
    match name {
        "mode" => Some(
            PredictionOutput::MODES
                .map(PredictionOutput::mode_id)
                .into(),
        ),
        "language" => Some(BuiltinLanguage::ALL.map(BuiltinLanguage::id).into()),
        "target" => Some(TranslationLanguage::ALL.map(TranslationLanguage::id).into()),
        _ => None,
    }
}

impl AssistantProposal {
    /// Structural validation only, retaining canonical unsigned integer data.
    /// Use `prepare` before accepting a proposal for this assistant's UI workflow.
    pub fn validate(&self) -> Result<(), AssistantError> {
        let invalid = AssistantError::InvalidProposal;
        let spec = registry::find(&self.operation).ok_or(invalid)?;
        if !eligible(spec) {
            return Err(invalid);
        }
        self.validate_arguments(spec)
    }

    pub(super) fn validate_arguments(&self, spec: &OperationSpec) -> Result<(), AssistantError> {
        let invalid = AssistantError::InvalidProposal;
        if spec.name != self.operation {
            return Err(invalid);
        }
        let arguments = self.arguments.as_object().ok_or(invalid)?;
        let parameters: Vec<_> = spec
            .parameters
            .iter()
            .filter(|(name, _)| *name != "revision")
            .collect();
        if arguments.len() != parameters.len() {
            return Err(invalid);
        }
        for (name, kind) in parameters {
            let value = arguments.get(*name).ok_or(invalid)?;
            if let Some(choices) = argument_choices(name) {
                if !choices.contains(&value.as_str().ok_or(invalid)?) {
                    return Err(invalid);
                }
                continue;
            }
            match *kind {
                "integer"
                    if value.as_str().is_some_and(|text| {
                        text.parse::<u64>()
                            .is_ok_and(|number| number.to_string() == text)
                    }) => {}
                "string"
                    if value.as_str().is_some_and(|text| {
                        text.len() <= MAX_PROPOSAL_TEXT_BYTES
                            && text.chars().count() <= MAX_PROPOSAL_TEXT_SCALARS
                            && !text.chars().any(char::is_control)
                    }) => {}
                _ => return Err(invalid),
            }
        }
        Ok(())
    }

    /// Prepare immutable data for later presentation, not permission to execute.
    /// Index bounds reflect the native frame's capacity, not its live contents.
    /// The owner still checks current availability, grants and revisions.
    pub fn prepare(&self) -> Result<PreparedAssistantOperation, AssistantError> {
        self.validate()?;
        let spec = registry::find(&self.operation).ok_or(AssistantError::InvalidProposal)?;
        if !preparable(spec) {
            return Err(AssistantError::InvalidProposal);
        }
        if let Some(index) = self.arguments.get("index")
            && index
                .as_str()
                .and_then(|text| text.parse::<u64>().ok())
                .is_none_or(|index| index >= MAX_PROPOSAL_CANDIDATES)
        {
            return Err(AssistantError::InvalidProposal);
        }
        Ok(PreparedAssistantOperation {
            operation: spec.id,
            arguments: self.arguments.clone(),
        })
    }
}

/// No Debug/Serialize: literal arguments may be private. Construction is only
/// through validated preparation; there is no grant, target or revision state.
#[derive(Clone, PartialEq, Eq)]
pub struct PreparedAssistantOperation {
    operation: OperationId,
    arguments: Value,
}

impl PreparedAssistantOperation {
    fn specification(&self) -> &'static OperationSpec {
        registry::OPERATIONS
            .iter()
            .find(|spec| spec.id == self.operation)
            .expect("prepared assistant operations are registered")
    }

    pub fn operation_id(&self) -> OperationId {
        self.operation
    }

    pub fn operation(&self) -> &'static str {
        self.specification().name
    }

    /// Capability requirement, never evidence that a caller possesses it.
    pub fn capability(&self) -> &'static str {
        self.specification().capability.as_str()
    }

    pub fn data_arguments(&self) -> Value {
        self.arguments.clone()
    }

    /// Format arguments with the owner's fresh revision where required. This
    /// helper does not verify that revision or bind the operation to any target.
    pub fn arguments(&self, revision: u64) -> Value {
        let mut arguments = self.data_arguments();
        if self.specification().requires_revision() {
            arguments
                .as_object_mut()
                .expect("prepared arguments are an object")
                .insert("revision".into(), Value::String(revision.to_string()));
        }
        arguments
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn advertised_shapes_include_native_operations_and_only_reviewable_settings() {
        let expected: Vec<_> = registry::OPERATIONS
            .iter()
            .filter(|spec| eligible(spec))
            .collect();
        let actual: Vec<_> = available_operations().collect();
        assert_eq!(actual.iter().filter(|s| s.native).count(), 29);
        assert_eq!(
            actual
                .iter()
                .filter(|s| !s.native)
                .map(|s| s.id)
                .collect::<Vec<_>>(),
            [
                OperationId::CompletionRead,
                OperationId::CompletionSet,
                OperationId::InputLanguageSet,
                OperationId::TranslationPrepare
            ]
        );
        assert_eq!(
            actual.iter().map(|spec| spec.id).collect::<Vec<_>>(),
            expected.iter().map(|spec| spec.id).collect::<Vec<_>>()
        );
        for spec in actual {
            let arguments = spec
                .parameters
                .iter()
                .filter(|(name, _)| *name != "revision")
                .map(|(name, kind)| {
                    (
                        (*name).into(),
                        if let Some(choices) = argument_choices(name) {
                            json!(choices[0])
                        } else if *kind == "integer" {
                            json!("0")
                        } else {
                            json!("literal 中日文")
                        },
                    )
                })
                .collect::<serde_json::Map<_, _>>();
            let prepared = AssistantProposal {
                operation: spec.name.into(),
                arguments: arguments.into(),
            }
            .prepare()
            .unwrap();
            assert_eq!(prepared.capability(), spec.capability.as_str());
        }
    }

    #[test]
    fn panel_language_choices_reject_unregistered_ids_source_text_and_authority() {
        for (operation, field, valid, unsupported) in [
            ("suzaku.settings.language.set", "language", "ja", "pt"),
            ("suzaku.translation.prepare", "target", "pt", "ru"),
        ] {
            let proposal = |arguments| AssistantProposal {
                operation: operation.into(),
                arguments,
            };
            assert!(proposal(json!({field:valid})).prepare().is_ok());
            for arguments in [
                json!({field:unsupported}),
                json!({field:"zh"}),
                json!({field:"JA"}),
                json!({field:"en "}),
                json!({field:valid,"text":"draft"}),
                json!({field:valid,"revision":"1"}),
                json!({field:valid,"grant":true}),
                json!({field:valid,"send":true}),
                json!({field:valid,"apply":true}),
            ] {
                assert!(proposal(arguments).prepare().is_err());
            }
        }
    }

    #[test]
    fn completion_proposals_accept_exact_modes_without_owner_fields_or_extra_settings() {
        for arguments in [
            json!({}),
            json!({"mode":true}),
            json!({"mode":"DEEP"}),
            json!({"mode":"deep "}),
            json!({"mode":"deep","revision":"1"}),
            json!({"mode":"deep","llm_enabled":true}),
            json!({"mode":"deep","llm_cloud_consent":true}),
        ] {
            assert!(
                AssistantProposal {
                    operation: "suzaku.completion.set".into(),
                    arguments
                }
                .prepare()
                .is_err()
            );
        }
        assert!(
            AssistantProposal {
                operation: "suzaku.settings.revision".into(),
                arguments: json!({})
            }
            .prepare()
            .is_err()
        );
    }

    #[test]
    fn new_unknown_shapes_are_not_silently_advertised_or_prepared() {
        let current = registry::find("suzaku.draft.replace").unwrap();
        for parameters in [
            &[("path", "string")][..],
            &[("text", "boolean")][..],
            &[("index", "integer"), ("text", "string")][..],
            &[("revision", "string")][..],
        ] {
            assert!(!preparable(&OperationSpec {
                parameters,
                ..*current
            }));
        }
        assert!(!preparable(&OperationSpec {
            native: false,
            ..*current
        }));
        assert!(!preparable(&OperationSpec {
            capability: Capability::Language,
            ..*current
        }));
    }

    #[test]
    fn preparation_owns_literal_data_but_never_authority_or_target_state() {
        let mut proposal = AssistantProposal {
            operation: "suzaku.draft.replace".into(),
            arguments: json!({"text":"literal 日本語"}),
        };
        let prepared = proposal.prepare().unwrap();
        proposal.arguments["text"] = json!("changed");
        let mut supplied = prepared.arguments(41);
        supplied["revision"] = json!("99");
        supplied["grant"] = json!("forged");
        assert_eq!(prepared.data_arguments(), json!({"text":"literal 日本語"}));
        assert_eq!(
            prepared.arguments(73),
            json!({"text":"literal 日本語", "revision":"73"})
        );
        for forbidden in [
            "revision",
            "grant",
            "capability",
            "host",
            "context",
            "target",
        ] {
            let mut arguments = prepared.data_arguments();
            arguments[forbidden] = json!("forged");
            assert!(
                AssistantProposal {
                    operation: prepared.operation().into(),
                    arguments
                }
                .prepare()
                .is_err()
            );
        }
    }
}
