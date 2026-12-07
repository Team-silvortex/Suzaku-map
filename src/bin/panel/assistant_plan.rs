//! Single-operation plans from local commands or validated model proposals.
//! This module performs neither inference nor execution.
//!
//! A plan contains neither authority nor a target revision. The owning UI must
//! obtain a fresh, explicitly authorized target and supply its revision only
//! when dispatching. Text after an explicit command separator is literal data,
//! never Lese source, JSON, a second command or a shell program.

use serde_json::{Value, json};
use suzaku_map::leselang::registry::{self, OperationId, OperationSpec, Target};

const MAX_COMMAND_BYTES: usize = 1040;
const MAX_TEXT_BYTES: usize = 1024;
const MAX_TEXT_SCALARS: usize = 256;

#[derive(Clone, PartialEq, Eq)]
enum Argument {
    None,
    Text(String),
    Index(u64),
}

/// Deliberately not Debug/Serialize: a plan may contain private literal text.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct AssistantPlan {
    operation: OperationId,
    argument: Argument,
}

impl AssistantPlan {
    fn specification(&self) -> &'static OperationSpec {
        registry::OPERATIONS
            .iter()
            .find(|specification| specification.id == self.operation)
            .expect("private plans contain only registered operations")
    }

    pub(super) fn operation(&self) -> &'static str {
        self.specification().name
    }

    /// Revision comes from the owner's execution target, never command text.
    /// Only operations that declare a revision receive that field, including
    /// revision-fenced reads.
    pub(super) fn arguments(&self, revision: u64) -> Value {
        match &self.argument {
            Argument::Text(text) => json!({"text": text, "revision": revision.to_string()}),
            Argument::Index(index) if self.specification().requires_revision() => {
                json!({"index": index.to_string(), "revision": revision.to_string()})
            }
            Argument::Index(index) => json!({"index": index.to_string()}),
            Argument::None if self.specification().requires_revision() => {
                json!({"revision": revision.to_string()})
            }
            Argument::None => json!({}),
        }
    }

    pub(super) fn capability(&self) -> &'static str {
        self.specification().capability.as_str()
    }

    /// Owner-generated preview, independent of the model's explanation.
    pub(super) fn preview(&self) -> String {
        let mut arguments = self.arguments(0);
        arguments.as_object_mut().unwrap().remove("revision");
        format!("{} {}", self.operation(), arguments)
    }

    /// Static UI/localization key. Never includes the plan's literal argument.
    pub(super) fn label(&self) -> &'static str {
        match self.operation {
            OperationId::DraftRead => "Read draft",
            OperationId::SeedRead => "Read seed",
            OperationId::CandidatesList => "List candidates",
            OperationId::CandidatesNext => "Next candidate",
            OperationId::CandidatesPrevious => "Previous candidate",
            OperationId::CandidatesSelect => "Select candidate",
            OperationId::CandidatesAdopt => "Adopt candidate",
            OperationId::DraftAppend => "Append text",
            OperationId::DraftReplace => "Replace draft",
            OperationId::DraftClear => "Clear draft",
            OperationId::DraftBackspace => "Backspace",
            OperationId::DraftDeleteLast => "Backspace",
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
            // Both constructors admit only registered native Read/Edit plans;
            // expansion requires a separately reviewed label and arguments.
            _ => unreachable!("operation is not an assistant command"),
        }
    }
}

/// Admit typed model data into the same plan representation as local commands.
/// The current target and revision remain owned by the confirmation path.
pub(super) fn from_proposal(
    proposal: &suzaku_map::assistant::AssistantProposal,
) -> Result<AssistantPlan, &'static str> {
    proposal
        .validate()
        .map_err(|_| "assistant_invalid_proposal")?;
    let spec = registry::find(&proposal.operation).ok_or("assistant_invalid_proposal")?;
    let argument = if let Some(text) = proposal.arguments.get("text").and_then(Value::as_str) {
        Argument::Text(text.into())
    } else if let Some(index) = proposal.arguments.get("index").and_then(Value::as_str) {
        let index = index
            .parse::<u64>()
            .map_err(|_| "assistant_invalid_index")?;
        if index >= 32 {
            return Err("assistant_invalid_index");
        }
        Argument::Index(index)
    } else {
        Argument::None
    };
    plan(spec.id, argument)
}

fn plan(operation: OperationId, argument: Argument) -> Result<AssistantPlan, &'static str> {
    let specification = registry::OPERATIONS
        .iter()
        .find(|specification| specification.id == operation)
        .filter(|specification| specification.available_for(Target::Native))
        .ok_or("assistant_operation_unavailable")?;
    if !matches!(
        specification.capability.as_str(),
        "suzaku.read" | "suzaku.edit"
    ) {
        return Err("assistant_operation_unavailable");
    }
    Ok(AssistantPlan {
        operation,
        argument,
    })
}

fn literal(operation: OperationId, text: &str) -> Result<AssistantPlan, &'static str> {
    if text.len() > MAX_TEXT_BYTES
        || text.chars().count() > MAX_TEXT_SCALARS
        || text.chars().any(char::is_control)
    {
        return Err("assistant_invalid_text");
    }
    plan(operation, Argument::Text(text.into()))
}

fn indexed(operation: OperationId, text: &str) -> Result<AssistantPlan, &'static str> {
    let index = text
        .parse::<u64>()
        .ok()
        .filter(|index| (1..=32).contains(index) && index.to_string() == text)
        .ok_or("assistant_invalid_index")?;
    plan(operation, Argument::Index(index - 1))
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
        "/clear" => Some(OperationId::DraftClear),
        "/backspace" => Some(OperationId::DraftBackspace),
        "/continue" => Some(OperationId::CompositionContinue),
        "/language" => Some(OperationId::LanguageRead),
        "/revision" => Some(OperationId::Revision),
        "/count" => Some(OperationId::CandidatesCount),
        "/selected" => Some(OperationId::CandidatesSelected),
        "/mode" => Some(OperationId::CompositionMode),
        _ => None,
    };
    if let Some(operation) = operation {
        return plan(operation, Argument::None);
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
        "/select" | "/adopt" | "/kind" | "/source" | "/weight" => Err("assistant_invalid_index"),
        _ => Err("assistant_unknown_command"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn commands_cannot_commit_change_language_escalate_or_supply_revision() {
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
            "/select 1",
            "/adopt 1",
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
