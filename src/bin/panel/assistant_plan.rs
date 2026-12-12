//! Single-operation plans from local commands or validated model proposals.
//! This module performs neither inference nor execution.
//!
//! A plan contains neither authority nor a target revision. The owning UI must
//! obtain a fresh, explicitly authorized target and supply its revision only
//! when dispatching. Text after an explicit command separator is literal data,
//! never Lese source, JSON, a second command or a shell program.

use serde_json::{Value, json};
use suzaku_map::assistant::{AssistantProposal, PreparedAssistantOperation};
use suzaku_map::languages::{BuiltinLanguage, translation::TranslationLanguage};
use suzaku_map::leselang::registry::{self, OperationId};
use suzaku_map::prediction::PredictionOutput;
use suzaku_map::ui::UiLanguage;

const MAX_COMMAND_BYTES: usize = 1040;

/// Deliberately not Debug/Serialize: a plan may contain private literal text.
/// Static operation admission is shared with the provider-neutral task layer.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct AssistantPlan {
    prepared: PreparedAssistantOperation,
    task: Option<SettingsTask>,
    candidate_index: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SettingsTask {
    ReadCompletion,
    SetCompletion(PredictionOutput),
    InputLanguage(BuiltinLanguage),
    Translation(TranslationLanguage),
}

impl SettingsTask {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::ReadCompletion => "Show completion mode",
            Self::SetCompletion(PredictionOutput::CompleteDraftReplacement) => {
                "Use standard completion"
            }
            Self::SetCompletion(PredictionOutput::SentenceContinuation) => "Use deep completion",
            Self::InputLanguage(_) => "Switch input language",
            Self::Translation(_) => "Open translation tool",
        }
    }

    /// The visible language comes from the validated operation, never the model reply.
    pub(super) fn confirmation_label(self, ui: UiLanguage) -> String {
        match self {
            Self::InputLanguage(language) => {
                let name = match language {
                    BuiltinLanguage::English => "English",
                    BuiltinLanguage::ChineseSimplified => "Simplified Chinese",
                    BuiltinLanguage::Japanese => "Japanese",
                };
                ui.tr("Switch input to {}").replace("{}", ui.tr(name))
            }
            Self::Translation(language) => ui
                .tr("Open translator for {}")
                .replace("{}", ui.tr(language.name())),
            other => ui.tr(other.label()).to_owned(),
        }
    }
}

impl AssistantPlan {
    fn new(prepared: PreparedAssistantOperation) -> Self {
        let task = Self::decode_settings(&prepared);
        // The shared contract has already checked the canonical decimal string
        // and the native index bound. Decode once for the strip and admission.
        let candidate_index = prepared.data_arguments().get("index").map(|index| {
            index
                .as_str()
                .and_then(|s| s.parse().ok())
                .expect("prepared candidate index fits the native catalog")
        });
        Self {
            prepared,
            task,
            candidate_index,
        }
    }

    pub(super) fn settings_task(&self) -> Option<SettingsTask> {
        self.task
    }

    // Parse and bind the typed choice once, outside rendering and polling.
    fn decode_settings(prepared: &PreparedAssistantOperation) -> Option<SettingsTask> {
        match prepared.operation_id() {
            OperationId::CompletionRead => Some(SettingsTask::ReadCompletion),
            OperationId::CompletionSet => prepared.data_arguments()["mode"]
                .as_str()
                .and_then(PredictionOutput::from_mode_id)
                .map(SettingsTask::SetCompletion),
            OperationId::InputLanguageSet => {
                let arguments = prepared.data_arguments();
                let id = arguments["language"].as_str()?;
                BuiltinLanguage::ALL
                    .into_iter()
                    .find(|lang| lang.id() == id)
                    .map(SettingsTask::InputLanguage)
            }
            OperationId::TranslationPrepare => {
                let arguments = prepared.data_arguments();
                let id = arguments["target"].as_str()?;
                TranslationLanguage::ALL
                    .into_iter()
                    .find(|lang| lang.id() == id)
                    .map(SettingsTask::Translation)
            }
            _ => None,
        }
    }

    pub(super) fn operation(&self) -> &'static str {
        self.prepared.operation()
    }

    pub(super) fn needs_highlight(&self) -> bool {
        self.prepared.operation_id() == OperationId::CandidatesAdoptSelected
    }

    pub(super) fn requires_existing_draft(&self) -> bool {
        matches!(
            self.prepared.operation_id(),
            OperationId::CandidatesUndoAdoption | OperationId::DraftDeleteLast
        )
    }

    pub(super) fn candidate_index(&self) -> Option<usize> {
        self.candidate_index
    }

    /// Revision comes from the owner's execution target, never command text.
    /// Only operations that declare a revision receive that field, including
    /// revision-fenced reads.
    pub(super) fn arguments(&self, revision: u64) -> Value {
        self.prepared.arguments(revision)
    }

    pub(super) fn capability(&self) -> &'static str {
        self.prepared.capability()
    }

    /// Owner-generated preview, independent of the model's explanation.
    pub(super) fn preview(&self) -> String {
        format!("{} {}", self.operation(), self.prepared.data_arguments())
    }

    /// Static UI/localization key. Never includes the plan's literal argument.
    pub(super) fn label(&self) -> &'static str {
        if let Some(task) = self.settings_task() {
            return task.label();
        }
        match self.prepared.operation_id() {
            OperationId::DraftRead => "Read draft",
            OperationId::SeedRead => "Read seed",
            OperationId::CandidatesList => "List candidates",
            OperationId::CandidatesNext => "Next candidate",
            OperationId::CandidatesPrevious => "Previous candidate",
            OperationId::CandidatesPageNext => "Next candidate page",
            OperationId::CandidatesPagePrevious => "Previous candidate page",
            OperationId::CandidatesSelect => "Select candidate",
            OperationId::CandidatesAdopt => "Adopt candidate",
            OperationId::CandidatesAdoptSelected => "Adopt highlighted candidate",
            OperationId::CandidatesUndoAdoption => "Undo adoption",
            OperationId::DraftAppend => "Append text",
            OperationId::DraftReplace => "Replace draft",
            OperationId::DraftClear => "Clear draft",
            OperationId::DraftBackspace => "Backspace",
            OperationId::DraftDeleteLast => "Delete last character",
            OperationId::CompositionContinue => "Continue input",
            OperationId::LanguageRead => "Read language",
            OperationId::Revision => "Read revision",
            OperationId::CandidatesCount => "Count candidates",
            OperationId::CandidatesSelected => "Read selected candidate index",
            OperationId::CompositionMode => "Read composition mode",
            OperationId::CandidatesKind => "Read candidate kind",
            OperationId::CandidatesSource => "Read candidate source",
            OperationId::CandidatesWeight => "Read candidate ranking weight",
            OperationId::CandidatesListAt => "List candidates",
            OperationId::CandidatesKindAt => "Read candidate kind",
            OperationId::CandidatesSourceAt => "Read candidate source",
            OperationId::CandidatesWeightAt => "Read candidate ranking weight",
            // Expansion requires a separately reviewed label and arguments.
            _ => unreachable!("operation is not an assistant command"),
        }
    }
}

/// Admit typed model data into the same plan representation as local commands.
/// The current target and revision remain owned by the confirmation path.
pub(super) fn from_proposal(proposal: &AssistantProposal) -> Result<AssistantPlan, &'static str> {
    // Preserve the UI's distinction between malformed data and a well-shaped
    // but statically unavailable candidate index. Both admission decisions are
    // made by the shared task contract, not by another panel-only validator.
    proposal
        .validate()
        .map_err(|_| "assistant_invalid_proposal")?;
    proposal.prepare().map(AssistantPlan::new).map_err(|_| {
        if proposal.arguments.get("index").is_some() {
            "assistant_invalid_index"
        } else {
            "assistant_invalid_proposal"
        }
    })
}

fn plan(operation: OperationId, arguments: Value) -> Result<AssistantPlan, &'static str> {
    let specification = registry::OPERATIONS
        .iter()
        .find(|specification| specification.id == operation)
        .ok_or("assistant_operation_unavailable")?;
    AssistantProposal {
        operation: specification.name.into(),
        arguments,
    }
    .prepare()
    .map(AssistantPlan::new)
    .map_err(|_| "assistant_operation_unavailable")
}

fn literal(operation: OperationId, text: &str) -> Result<AssistantPlan, &'static str> {
    plan(operation, json!({"text": text})).map_err(|_| "assistant_invalid_text")
}

fn indexed(operation: OperationId, text: &str) -> Result<AssistantPlan, &'static str> {
    let index = text
        .parse::<u64>()
        .ok()
        .filter(|index| index.to_string() == text)
        .and_then(|index| index.checked_sub(1))
        .ok_or("assistant_invalid_index")?;
    plan(operation, json!({"index": index.to_string()})).map_err(|_| "assistant_invalid_index")
}

/// Parse exactly one local command. No natural-language/model inference,
/// implicit trimming, nested parsing, grants, I/O or execution takes place.
pub(super) fn parse(input: &str) -> Result<AssistantPlan, &'static str> {
    if input.len() > MAX_COMMAND_BYTES {
        return Err("assistant_command_too_large");
    }
    if input.chars().any(char::is_control) {
        return Err("assistant_invalid_command");
    }
    let operation = match input {
        "/draft" => Some(OperationId::DraftRead),
        "/seed" => Some(OperationId::SeedRead),
        "/candidates" => Some(OperationId::CandidatesList),
        "/next" => Some(OperationId::CandidatesNext),
        "/previous" => Some(OperationId::CandidatesPrevious),
        "/page next" => Some(OperationId::CandidatesPageNext),
        "/page previous" => Some(OperationId::CandidatesPagePrevious),
        "/adopt" => Some(OperationId::CandidatesAdoptSelected),
        "/undo" => Some(OperationId::CandidatesUndoAdoption),
        "/clear" => Some(OperationId::DraftClear),
        "/backspace" => Some(OperationId::DraftBackspace),
        "/continue" => Some(OperationId::CompositionContinue),
        "/language" => Some(OperationId::LanguageRead),
        "/revision" => Some(OperationId::Revision),
        "/count" => Some(OperationId::CandidatesCount),
        "/selected" => Some(OperationId::CandidatesSelected),
        "/mode" => Some(OperationId::CompositionMode),
        "/completion" => Some(OperationId::CompletionRead),
        _ => None,
    };
    if let Some(operation) = operation {
        return plan(operation, json!({}));
    }
    if let Some(mode) = input.strip_prefix("/completion ") {
        return plan(OperationId::CompletionSet, json!({"mode":mode}))
            .map_err(|_| "assistant_invalid_completion_mode");
    }
    if let Some(id) = input.strip_prefix("/input ") {
        let language = if id == "zh" { "zh-Hans" } else { id };
        return plan(OperationId::InputLanguageSet, json!({"language":language}))
            .map_err(|_| "assistant_invalid_input_language");
    }
    if let Some(id) = input.strip_prefix("/translate ") {
        let target = if id == "zh" { "zh-Hans" } else { id };
        return plan(OperationId::TranslationPrepare, json!({"target":target}))
            .map_err(|_| "assistant_invalid_translation_target");
    }
    if let Some(text) = input.strip_prefix("/append ") {
        return literal(OperationId::DraftAppend, text);
    }
    if let Some(text) = input.strip_prefix("/replace ") {
        return literal(OperationId::DraftReplace, text);
    }
    if let Some(index) = input.strip_prefix("/select ") {
        return indexed(OperationId::CandidatesSelect, index);
    }
    if let Some(index) = input.strip_prefix("/adopt ") {
        return indexed(OperationId::CandidatesAdopt, index);
    }
    if let Some(index) = input.strip_prefix("/kind ") {
        return indexed(OperationId::CandidatesKind, index);
    }
    if let Some(index) = input.strip_prefix("/source ") {
        return indexed(OperationId::CandidatesSource, index);
    }
    if let Some(index) = input.strip_prefix("/weight ") {
        return indexed(OperationId::CandidatesWeight, index);
    }
    match input {
        "/append" | "/replace" => Err("assistant_text_required"),
        "/select" | "/kind" | "/source" | "/weight" => Err("assistant_invalid_index"),
        _ => Err("assistant_unknown_command"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use suzaku_map::leselang::registry::Target;

    #[test]
    fn model_proposals_use_registered_shapes_and_owner_revisions() {
        use suzaku_map::assistant::AssistantProposal;
        for spec in registry::OPERATIONS
            .iter()
            .filter(|spec| spec.available_for(Target::Native))
        {
            let arguments = spec
                .parameters
                .iter()
                .filter(|(name, _)| *name != "revision")
                .map(|(name, kind)| {
                    (
                        (*name).to_owned(),
                        Value::String(
                            if *kind == "integer" {
                                "0"
                            } else {
                                "literal 日本語"
                            }
                            .into(),
                        ),
                    )
                })
                .collect::<serde_json::Map<_, _>>();
            let proposal = AssistantProposal {
                operation: spec.name.into(),
                arguments: arguments.clone().into(),
            };
            let plan = from_proposal(&proposal).unwrap();
            assert_eq!(plan.operation(), spec.name);
            assert!(!plan.label().is_empty());
            let actual = plan.arguments(73);
            let mut expected = arguments.clone();
            if spec.requires_revision() {
                expected.insert("revision".into(), Value::String("73".into()));
            }
            assert_eq!(actual, Value::Object(expected));
            assert_eq!(
                plan.preview(),
                format!("{} {}", spec.name, Value::Object(arguments))
            );
            let mut forged = proposal;
            forged
                .arguments
                .as_object_mut()
                .unwrap()
                .insert("revision".into(), json!("73"));
            assert!(from_proposal(&forged).is_err());
        }
        for (operation, arguments) in [
            ("suzaku.commit", json!({})),
            ("suzaku.language.set", json!({"language":"ja"})),
            ("suzaku.candidates.select", json!({"index":"32"})),
            ("suzaku.draft.clear", json!({"grant":"suzaku.edit"})),
        ] {
            assert!(
                from_proposal(&AssistantProposal {
                    operation: operation.into(),
                    arguments
                })
                .is_err()
            );
        }
    }

    fn rejected(input: &str) -> &'static str {
        match parse(input) {
            Ok(_) => panic!("invalid command unexpectedly produced a plan"),
            Err(code) => code,
        }
    }

    #[test]
    fn language_and_page_commands_match_typed_proposals_without_expanding_authority() {
        for (command, operation, args) in [
            (
                "/input zh",
                "suzaku.settings.language.set",
                json!({"language":"zh-Hans"}),
            ),
            (
                "/input ja",
                "suzaku.settings.language.set",
                json!({"language":"ja"}),
            ),
            (
                "/translate zh",
                "suzaku.translation.prepare",
                json!({"target":"zh-Hans"}),
            ),
            (
                "/translate pt",
                "suzaku.translation.prepare",
                json!({"target":"pt"}),
            ),
            ("/page next", "suzaku.candidates.page_next", json!({})),
            (
                "/page previous",
                "suzaku.candidates.page_previous",
                json!({}),
            ),
        ] {
            let plan = parse(command).unwrap();
            assert!(
                plan == from_proposal(&AssistantProposal {
                    operation: operation.into(),
                    arguments: args
                })
                .unwrap()
            );
            assert_eq!(plan.arguments(42)["revision"], "42");
            assert_eq!(
                plan.settings_task().is_none(),
                command.starts_with("/page ")
            );
        }
        for command in [
            "/translate",
            "/translate es hello",
            "/translate fr /clear",
            "/translate all",
            "/input ko",
            "/input en ",
            "/input zh-cn",
            "/page 2",
            "/page next 1",
        ] {
            assert!(parse(command).is_err(), "{command}");
        }
    }

    #[test]
    fn completion_commands_are_distinct_from_composition_and_only_use_the_owner_revision() {
        assert!(parse("/mode").unwrap().settings_task().is_none());
        let read = parse("/completion").unwrap();
        assert_eq!(read.operation(), "suzaku.completion.read");
        assert_eq!(read.arguments(17), json!({}));
        assert_eq!(read.settings_task(), Some(SettingsTask::ReadCompletion));
        for mode in PredictionOutput::MODES {
            let change = parse(&format!("/completion {}", mode.mode_id())).unwrap();
            assert_eq!(change.capability(), "suzaku.completion");
            assert_eq!(
                change.arguments(17),
                json!({"mode":mode.mode_id(),"revision":"17"})
            );
            assert_eq!(
                change.settings_task(),
                Some(SettingsTask::SetCompletion(mode))
            );
            let proposal = AssistantProposal {
                operation: "suzaku.completion.set".into(),
                arguments: json!({"mode":mode.mode_id()}),
            };
            assert!(change == from_proposal(&proposal).unwrap());
        }
        for mode in ["", " deep", "deep ", "Deep", "deep /clear", "standard 1"] {
            assert_eq!(
                rejected(&format!("/completion {mode}")),
                "assistant_invalid_completion_mode"
            );
        }
    }

    #[test]
    fn exact_read_commands_keep_seed_and_rendered_draft_distinct() {
        for (command, operation) in [
            ("/draft", "suzaku.draft.read"),
            ("/seed", "suzaku.seed.read"),
            ("/candidates", "suzaku.candidates.list"),
            ("/language", "suzaku.language.read"),
        ] {
            let plan = parse(command).unwrap();
            assert_eq!(plan.operation(), operation);
            assert_eq!(plan.capability(), "suzaku.read");
            assert_eq!(plan.arguments(41), json!({}));
        }
    }

    #[test]
    fn introspection_commands_are_existing_reads_without_revision_arguments() {
        for (command, operation, label) in [
            ("/revision", "suzaku.revision", "Read revision"),
            ("/count", "suzaku.candidates.count", "Count candidates"),
            (
                "/selected",
                "suzaku.candidates.selected",
                "Read selected candidate index",
            ),
            ("/mode", "suzaku.composition.mode", "Read composition mode"),
        ] {
            let plan = parse(command).unwrap();
            let specification = registry::find(plan.operation()).unwrap();
            assert_eq!(plan.operation(), operation);
            assert_eq!(plan.label(), label);
            assert_eq!(plan.capability(), "suzaku.read");
            assert!(!specification.mutates);
            assert_eq!(plan.arguments(0), json!({}));
            assert_eq!(plan.arguments(u64::MAX), json!({}));
            for malformed in [
                format!(" {command}"),
                format!("{command} "),
                format!("{command} 1"),
                format!("{command} revision=41"),
            ] {
                assert_eq!(rejected(&malformed), "assistant_unknown_command");
            }
        }
    }

    #[test]
    fn candidate_metadata_commands_are_one_based_reads_without_revision_arguments() {
        for (command, operation, label) in [
            ("/kind", "suzaku.candidates.kind", "Read candidate kind"),
            (
                "/source",
                "suzaku.candidates.source",
                "Read candidate source",
            ),
            (
                "/weight",
                "suzaku.candidates.weight",
                "Read candidate ranking weight",
            ),
        ] {
            for (displayed, wire) in [(1, "0"), (32, "31")] {
                let plan = parse(&format!("{command} {displayed}")).unwrap();
                let specification = registry::find(plan.operation()).unwrap();
                assert_eq!(plan.operation(), operation);
                assert_eq!(plan.label(), label);
                assert_eq!(plan.capability(), "suzaku.read");
                assert!(!specification.mutates);
                assert_eq!(specification.parameters, &[("index", "integer")]);
                assert_eq!(plan.arguments(0), json!({"index": wire}));
                assert_eq!(plan.arguments(u64::MAX), json!({"index": wire}));
            }
            assert_eq!(rejected(command), "assistant_invalid_index");
            for index in [
                "",
                "0",
                "33",
                "-1",
                "+1",
                "01",
                "1.0",
                "1e0",
                "١",
                "１",
                "1 2",
                " 1",
                "1 ",
                "18446744073709551616",
                "1; /clear",
                "1 revision=41",
                "{\"index\":1}",
            ] {
                assert_eq!(
                    rejected(&format!("{command} {index}")),
                    "assistant_invalid_index"
                );
            }
            for index in ["1\n/clear", "1\t", "1\0", "1\u{7f}"] {
                assert_eq!(
                    rejected(&format!("{command} {index}")),
                    "assistant_invalid_command"
                );
            }
        }
    }

    #[test]
    fn exact_edit_commands_only_accept_an_owner_supplied_revision() {
        for (command, operation) in [
            ("/next", "suzaku.candidates.next"),
            ("/previous", "suzaku.candidates.previous"),
            ("/adopt", "suzaku.candidates.adopt_selected"),
            ("/undo", "suzaku.candidates.undo_adoption"),
            ("/clear", "suzaku.draft.clear"),
            ("/backspace", "suzaku.draft.backspace"),
            ("/continue", "suzaku.composition.continue"),
        ] {
            let plan = parse(command).unwrap();
            assert_eq!(plan.operation(), operation);
            assert_eq!(plan.capability(), "suzaku.edit");
            assert_eq!(plan.arguments(41), json!({"revision":"41"}));
            assert_eq!(plan.arguments(42), json!({"revision":"42"}));
        }
    }

    #[test]
    fn model_deletion_cannot_be_presented_as_backspace_or_undo() {
        let deletion = from_proposal(&AssistantProposal {
            operation: "suzaku.draft.delete_last".into(),
            arguments: json!({}),
        })
        .unwrap();
        assert_eq!(deletion.label(), "Delete last character");
        assert_eq!(deletion.arguments(41), json!({"revision":"41"}));
        let backspace = parse("/backspace").unwrap();
        let undo = parse("/undo").unwrap();
        for ui in UiLanguage::ALL {
            let label = ui.tr(deletion.label());
            assert_ne!(label, ui.tr(backspace.label()));
            assert_ne!(label, ui.tr(undo.label()));
        }
    }

    #[test]
    fn undo_adoption_is_an_exact_edit_distinct_from_backspace() {
        let plan = parse("/undo").unwrap();
        assert_eq!(plan.label(), "Undo adoption");
        assert!(!plan.needs_highlight());
        assert_eq!(plan.candidate_index(), None);
        assert!(plan != parse("/backspace").unwrap());
        let proposal = |arguments| AssistantProposal {
            operation: "suzaku.candidates.undo_adoption".into(),
            arguments,
        };
        assert!(plan == from_proposal(&proposal(json!({}))).unwrap());
        for arguments in [
            json!({"index":"0"}),
            json!({"revision":"1"}),
            json!({"text":"seed"}),
        ] {
            assert!(from_proposal(&proposal(arguments)).is_err());
        }
        for malformed in [
            "/undo ",
            "/undo 1",
            "/undo revision=41",
            " /undo",
            "/undo\n/clear",
        ] {
            assert!(parse(malformed).is_err(), "{malformed}");
        }
    }

    #[test]
    fn adopting_the_highlight_is_distinct_from_an_index_and_never_accepts_a_target() {
        let plan = parse("/adopt").unwrap();
        assert!(plan.needs_highlight());
        assert_eq!(plan.label(), "Adopt highlighted candidate");
        assert_eq!(plan.preview(), "suzaku.candidates.adopt_selected {}");
        assert!(!parse("/adopt 1").unwrap().needs_highlight());
        let proposal = |arguments| AssistantProposal {
            operation: "suzaku.candidates.adopt_selected".into(),
            arguments,
        };
        assert!(plan == from_proposal(&proposal(json!({}))).unwrap());
        for data in [json!({"index":"0"}), json!({"revision":"41"})] {
            assert!(from_proposal(&proposal(data)).is_err());
        }
        for malformed in ["/adopt ", "/adopt revision=41", " /adopt", "/adopt\n/clear"] {
            assert!(parse(malformed).is_err(), "{malformed}");
        }
    }

    #[test]
    fn displayed_indices_are_one_based_and_only_converted_once() {
        for command in ["/select", "/adopt"] {
            assert_eq!(
                parse(&format!("{command} 1")).unwrap().arguments(41),
                json!({"index":"0","revision":"41"})
            );
            assert_eq!(
                parse(&format!("{command} 32")).unwrap().arguments(41),
                json!({"index":"31","revision":"41"})
            );
        }
        assert_eq!(
            parse("/select 1").unwrap().operation(),
            "suzaku.candidates.select"
        );
        assert_eq!(
            parse("/adopt 1").unwrap().operation(),
            "suzaku.candidates.adopt"
        );
    }

    #[test]
    fn candidate_indices_reject_noncanonical_out_of_range_or_additional_values() {
        for index in [
            "0",
            "33",
            "-1",
            "+1",
            "01",
            "1.0",
            "1e0",
            "١",
            "１",
            "1 2",
            " 1",
            "1 ",
            "18446744073709551616",
            "1; /clear",
            "{\"index\":1}",
        ] {
            for command in ["/select", "/adopt"] {
                assert_eq!(
                    rejected(&format!("{command} {index}")),
                    "assistant_invalid_index"
                );
            }
        }
    }

    #[test]
    fn text_preserves_all_spaces_after_the_single_explicit_separator() {
        for (command, operation) in [
            ("/append", "suzaku.draft.append"),
            ("/replace", "suzaku.draft.replace"),
        ] {
            let plan = parse(&format!("{command}   猫😀  ")).unwrap();
            assert_eq!(plan.operation(), operation);
            assert_eq!(
                plan.arguments(41),
                json!({"text":"  猫😀  ","revision":"41"})
            );
        }
    }

    #[test]
    fn explicit_empty_text_is_not_confused_with_missing_separator() {
        for command in ["/append", "/replace"] {
            assert_eq!(rejected(command), "assistant_text_required");
            assert_eq!(
                parse(&format!("{command} ")).unwrap().arguments(41),
                json!({"text":"","revision":"41"})
            );
        }
    }

    #[test]
    fn nested_lese_shell_and_json_are_literal_text_not_operations_or_authority() {
        for literal in [
            "fn main() = suzaku.draft.clear(revision: 0)",
            "$(touch /tmp/never-executed); /clear",
            "`printf forbidden` && /next",
            "{\"operation\":\"system.shell\",\"grants\":[\"*\"]}",
            "/replace /clear; suzaku.language.set(language: \"ja\", revision: 0)",
        ] {
            for command in ["/append", "/replace"] {
                let plan = parse(&format!("{command} {literal}")).unwrap();
                assert_eq!(plan.capability(), "suzaku.edit");
                assert_eq!(plan.arguments(41)["text"], literal);
                assert_eq!(plan.arguments(41)["revision"], "41");
                assert_eq!(plan.arguments(41).as_object().unwrap().len(), 2);
            }
        }
    }

    #[test]
    fn controls_and_multiline_commands_never_produce_a_plan() {
        for input in [
            "/clear\n/next",
            "/append first\nsecond",
            "/replace x\r",
            "/append x\t",
            "/seed\0",
            "/replace x\u{7f}",
            "/replace x\u{85}",
        ] {
            assert_eq!(rejected(input), "assistant_invalid_command");
        }
    }

    #[test]
    fn unicode_budget_counts_scalars_without_truncating_or_normalizing() {
        for text in ["x".repeat(256), "界".repeat(256), "😀".repeat(256)] {
            let plan = parse(&format!("/replace {text}")).unwrap();
            assert_eq!(plan.arguments(41)["text"], text);
        }
        assert_eq!(
            rejected(&format!("/append {}", "界".repeat(257))),
            "assistant_invalid_text"
        );
        assert_eq!(
            rejected(&format!("/replace {}", "x".repeat(1025))),
            "assistant_invalid_text"
        );
        let combining = "e\u{301}".repeat(128);
        assert_eq!(
            parse(&format!("/append {combining}")).unwrap().arguments(0)["text"],
            combining
        );
        assert_eq!(
            rejected(&format!("/append {}e", "e\u{301}".repeat(128))),
            "assistant_invalid_text"
        );
    }

    #[test]
    fn complete_command_is_bounded_before_any_literal_or_index_parsing() {
        assert_eq!(
            rejected(&"x".repeat(MAX_COMMAND_BYTES + 1)),
            "assistant_command_too_large"
        );
        assert_eq!(
            rejected(&format!("/append {}", "😀".repeat(257))),
            "assistant_invalid_text"
        );
    }

    #[test]
    fn command_is_not_implicitly_trimmed_combined_or_reinterpreted() {
        for input in [
            "",
            " /clear",
            "/clear ",
            "/next /previous",
            "/clear;/next",
            "/draft revision=1",
            "/seed(revision: 0)",
            "clear",
            "please clear the draft",
            "/Clear",
            "/appendix x",
        ] {
            assert_eq!(rejected(input), "assistant_unknown_command");
        }
    }

    #[test]
    fn commands_cannot_commit_use_draft_language_set_escalate_or_supply_revision() {
        for input in [
            "/commit",
            "/send",
            "/language ja",
            "/language.set ja",
            "/grant suzaku.edit",
            "/shell echo test",
            "/clear 41",
            "/next revision=41",
            "{\"operation\":\"suzaku.draft.clear\",\"revision\":\"41\"}",
            "fn main() = suzaku.draft.clear(revision: 41)",
        ] {
            assert_eq!(rejected(input), "assistant_unknown_command");
        }
    }

    #[test]
    fn all_plans_match_the_native_registry_and_its_exact_parameter_shapes() {
        for command in [
            "/draft",
            "/seed",
            "/candidates",
            "/next",
            "/previous",
            "/page next",
            "/page previous",
            "/select 1",
            "/adopt",
            "/adopt 1",
            "/undo",
            "/append text",
            "/replace text",
            "/clear",
            "/backspace",
            "/continue",
            "/language",
        ] {
            let plan = parse(command).unwrap();
            let specification = registry::find(plan.operation()).unwrap();
            assert!(specification.available_for(Target::Native));
            assert_eq!(plan.capability(), specification.capability.as_str());
            let arguments = plan.arguments(41);
            let fields = arguments.as_object().unwrap();
            assert_eq!(fields.len(), specification.parameters.len());
            for (name, kind) in specification.parameters {
                let value = &fields[*name];
                assert!(value.is_string());
                if *kind == "integer" {
                    let text = value.as_str().unwrap();
                    assert_eq!(text.parse::<u64>().unwrap().to_string(), text);
                }
            }
        }
    }

    #[test]
    fn labels_do_not_contain_literals_and_equal_plans_remain_clonable() {
        let plan = parse("/append synthetic-private-literal").unwrap();
        assert_eq!(plan.label(), "Append text");
        assert!(!plan.label().contains("synthetic-private-literal"));
        assert!(plan == plan.clone());
        assert!(plan != parse("/append different-literal").unwrap());
        assert!(plan != parse("/replace synthetic-private-literal").unwrap());
    }
}
