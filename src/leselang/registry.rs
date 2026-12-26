//! One typed registry for discovery, authority and operation dispatch.
//!
//! Worker catalogs contain only the four fields admitted by the upstream
//! scalar protocol. Target coverage is intentionally a separate description:
//! discovering an operation does not grant its capability or attach a host.

use super::keyboard::KeyboardSetting;
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OperationId {
    Revision,
    DraftRead,
    DraftReplace,
    CandidatesList,
    CandidatesSelect,
    LanguageRead,
    LanguageSet,
    SeedRead,
    DraftAppend,
    DraftClear,
    DraftDeleteLast,
    CandidatesCount,
    CandidatesSelected,
    CandidatesNext,
    CandidatesPrevious,
    LanguagesList,
    CompositionMode,
    PredictionStatus,
    CandidatesAdopt,
    DraftBackspace,
    CompositionContinue,
    CandidatesKind,
    CandidatesSource,
    CandidatesWeight,
    CandidatesListAt,
    CandidatesKindAt,
    CandidatesSourceAt,
    CandidatesWeightAt,
    SettingsRevision,
    CompletionRead,
    CompletionSet,
    CandidatesPageNext,
    CandidatesPagePrevious,
    InputLanguageSet,
    TranslationPrepare,
    CandidatesAdoptSelected,
    CandidatesUndoAdoption,
    CompletionTune,
    Keyboard(KeyboardSetting),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Local,
    Native,
    Settings,
    Keyboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    Read,
    Edit,
    Language,
    Completion,
    Translation,
    Keyboard,
}

impl Capability {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "suzaku.read",
            Self::Edit => "suzaku.edit",
            Self::Language => "suzaku.language",
            Self::Completion => "suzaku.completion",
            Self::Translation => "suzaku.translation",
            Self::Keyboard => "suzaku.keyboard",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OperationSpec {
    pub id: OperationId,
    pub name: &'static str,
    pub parameters: &'static [(&'static str, &'static str)],
    pub result: &'static str,
    pub capability: Capability,
    pub mutates: bool,
    pub local: bool,
    pub native: bool,
}

impl OperationSpec {
    pub const fn available_for(&self, target: Target) -> bool {
        match target {
            Target::Local => self.local,
            Target::Native => self.native,
            Target::Settings => matches!(
                self.id,
                OperationId::SettingsRevision
                    | OperationId::CompletionRead
                    | OperationId::CompletionSet
                    | OperationId::InputLanguageSet
                    | OperationId::TranslationPrepare
            ),
            Target::Keyboard => matches!(
                self.id,
                OperationId::SettingsRevision | OperationId::Keyboard(_)
            ),
        }
    }

    pub fn requires_revision(&self) -> bool {
        self.parameters.contains(&("revision", "integer"))
    }

    pub(super) fn declaration(&self) -> Value {
        let parameters: Map<String, Value> = self
            .parameters
            .iter()
            .map(|(name, value_type)| ((*name).into(), json!(value_type)))
            .collect();
        json!({
            "name": self.name,
            "parameters": parameters,
            "result": self.result,
            "capability": self.capability.as_str(),
        })
    }
}

/// Keyboard-owner preview only. It is intentionally outside all worker
/// catalogs. A phone tier is not the desktop draft replacement/output mode.
/// The host binds a reviewed proposal to its current completion grant revision.
pub(crate) const KEYBOARD_TUNE: OperationSpec = OperationSpec {
    id: OperationId::CompletionTune,
    name: "suzaku.completion.tune",
    parameters: &[("level", "string"), ("revision", "integer")],
    result: "integer",
    capability: Capability::Completion,
    mutates: true,
    local: false,
    native: false,
};

#[cfg(any(target_os = "android", test))]
pub(crate) const KEYBOARD_LEVELS: [&str; 3] = ["quick", "balanced", "deep"];

/// The original seven declarations retain their names, signatures and order.
/// Each target publishes a bounded subset, not unsupported stub handlers.
pub const OPERATIONS: &[OperationSpec] = &[
    OperationSpec {
        id: OperationId::Revision,
        name: "suzaku.revision",
        parameters: &[],
        result: "integer",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::DraftRead,
        name: "suzaku.draft.read",
        parameters: &[],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::DraftReplace,
        name: "suzaku.draft.replace",
        parameters: &[("text", "string"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesList,
        name: "suzaku.candidates.list",
        parameters: &[],
        result: "string_list",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesSelect,
        name: "suzaku.candidates.select",
        parameters: &[("index", "integer"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::LanguageRead,
        name: "suzaku.language.read",
        parameters: &[],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::LanguageSet,
        name: "suzaku.language.set",
        parameters: &[("language", "string"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Language,
        mutates: true,
        local: true,
        native: false,
    },
    OperationSpec {
        id: OperationId::SeedRead,
        name: "suzaku.seed.read",
        parameters: &[],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::DraftAppend,
        name: "suzaku.draft.append",
        parameters: &[("text", "string"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::DraftClear,
        name: "suzaku.draft.clear",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::DraftDeleteLast,
        name: "suzaku.draft.delete_last",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesCount,
        name: "suzaku.candidates.count",
        parameters: &[],
        result: "integer",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesSelected,
        name: "suzaku.candidates.selected",
        parameters: &[],
        result: "integer",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesNext,
        name: "suzaku.candidates.next",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesPrevious,
        name: "suzaku.candidates.previous",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::LanguagesList,
        name: "suzaku.languages.list",
        parameters: &[],
        result: "string_list",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: false,
    },
    OperationSpec {
        id: OperationId::CompositionMode,
        name: "suzaku.composition.mode",
        parameters: &[],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::PredictionStatus,
        name: "suzaku.prediction.status",
        parameters: &[],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: false,
    },
    OperationSpec {
        id: OperationId::CandidatesAdopt,
        name: "suzaku.candidates.adopt",
        parameters: &[("index", "integer"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: false,
        native: true,
    },
    OperationSpec {
        id: OperationId::DraftBackspace,
        name: "suzaku.draft.backspace",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: false,
        native: true,
    },
    OperationSpec {
        id: OperationId::CompositionContinue,
        name: "suzaku.composition.continue",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: false,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesKind,
        name: "suzaku.candidates.kind",
        parameters: &[("index", "integer")],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesSource,
        name: "suzaku.candidates.source",
        parameters: &[("index", "integer")],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesWeight,
        name: "suzaku.candidates.weight",
        parameters: &[("index", "integer")],
        result: "integer",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesListAt,
        name: "suzaku.candidates.list_at",
        parameters: &[("revision", "integer")],
        result: "string_list",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesKindAt,
        name: "suzaku.candidates.kind_at",
        parameters: &[("index", "integer"), ("revision", "integer")],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesSourceAt,
        name: "suzaku.candidates.source_at",
        parameters: &[("index", "integer"), ("revision", "integer")],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesWeightAt,
        name: "suzaku.candidates.weight_at",
        parameters: &[("index", "integer"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Read,
        mutates: false,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::SettingsRevision,
        name: "suzaku.settings.revision",
        parameters: &[],
        result: "integer",
        capability: Capability::Read,
        mutates: false,
        local: false,
        native: false,
    },
    OperationSpec {
        id: OperationId::CompletionRead,
        name: "suzaku.completion.read",
        parameters: &[],
        result: "string",
        capability: Capability::Read,
        mutates: false,
        local: false,
        native: false,
    },
    OperationSpec {
        id: OperationId::CompletionSet,
        name: "suzaku.completion.set",
        parameters: &[("mode", "string"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Completion,
        mutates: true,
        local: false,
        native: false,
    },
    OperationSpec {
        id: OperationId::CandidatesPageNext,
        name: "suzaku.candidates.page_next",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: false,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesPagePrevious,
        name: "suzaku.candidates.page_previous",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: false,
        native: true,
    },
    OperationSpec {
        id: OperationId::InputLanguageSet,
        name: "suzaku.settings.language.set",
        parameters: &[("language", "string"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Language,
        mutates: true,
        local: false,
        native: false,
    },
    OperationSpec {
        id: OperationId::TranslationPrepare,
        name: "suzaku.translation.prepare",
        parameters: &[("target", "string"), ("revision", "integer")],
        result: "integer",
        capability: Capability::Translation,
        mutates: true,
        local: false,
        native: false,
    },
    OperationSpec {
        id: OperationId::CandidatesAdoptSelected,
        name: "suzaku.candidates.adopt_selected",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    OperationSpec {
        id: OperationId::CandidatesUndoAdoption,
        name: "suzaku.candidates.undo_adoption",
        parameters: &[("revision", "integer")],
        result: "integer",
        capability: Capability::Edit,
        mutates: true,
        local: true,
        native: true,
    },
    KeyboardSetting::Hand.spec(),
    KeyboardSetting::NumberRow.spec(),
    KeyboardSetting::Haptics.spec(),
    KeyboardSetting::AutoCapitalization.spec(),
    KeyboardSetting::Theme.spec(),
    KeyboardSetting::DayNight.spec(),
];

pub fn find(name: &str) -> Option<&'static OperationSpec> {
    OPERATIONS.iter().find(|operation| operation.name == name)
}

/// Exact worker-v4 scalar declarations; discovery conveys no authority.
pub fn catalog_for(target: Target) -> Value {
    let operations: Vec<_> = OPERATIONS
        .iter()
        .filter(|operation| operation.available_for(target))
        .map(OperationSpec::declaration)
        .collect();
    json!({
        "schema_version": 1,
        "profile": "lese.operations",
        "operations": operations,
    })
}

/// Target support metadata, never supplied as a worker operation catalog.
pub fn coverage() -> Value {
    let operations: Vec<_> = OPERATIONS
        .iter()
        .map(|operation| {
            json!({
                "name": operation.name,
                "capability": operation.capability.as_str(),
                "mutates": operation.mutates,
                "requires_revision": operation.requires_revision(),
                "local": operation.local,
                "native": operation.native,
                "settings": operation.available_for(Target::Settings),
                "keyboard": operation.available_for(Target::Keyboard),
            })
        })
        .collect();
    let count = |target| {
        OPERATIONS
            .iter()
            .filter(|operation| operation.available_for(target))
            .count()
    };
    json!({
        "schema_version": 1,
        "kind": "suzaku_leselang_coverage",
        "profile": "lese.operations",
        "operations": operations,
        "targets": {
            "local": {"operation_count": count(Target::Local)},
            "native": {"operation_count": count(Target::Native)},
            "settings": {"operation_count": count(Target::Settings)},
            "keyboard": {"operation_count": count(Target::Keyboard)},
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn original_seven_declarations_are_unchanged_and_first() {
        let expected = json!([
            {"name":"suzaku.revision","parameters":{},"result":"integer","capability":"suzaku.read"},
            {"name":"suzaku.draft.read","parameters":{},"result":"string","capability":"suzaku.read"},
            {"name":"suzaku.draft.replace","parameters":{"text":"string","revision":"integer"},"result":"integer","capability":"suzaku.edit"},
            {"name":"suzaku.candidates.list","parameters":{},"result":"string_list","capability":"suzaku.read"},
            {"name":"suzaku.candidates.select","parameters":{"index":"integer","revision":"integer"},"result":"integer","capability":"suzaku.edit"},
            {"name":"suzaku.language.read","parameters":{},"result":"string","capability":"suzaku.read"},
            {"name":"suzaku.language.set","parameters":{"language":"string","revision":"integer"},"result":"integer","capability":"suzaku.language"}
        ]);
        let catalog = catalog_for(Target::Local);
        assert_eq!(
            &catalog["operations"].as_array().unwrap()[..7],
            expected.as_array().unwrap()
        );
    }

    #[test]
    fn original_eighteen_target_declarations_keep_their_exact_types_and_order() {
        for (target, expected) in [
            (
                Target::Local,
                "41c407714d2a629a5f1dbd37aa1c301c3709f3c64f911fe0fb443e5bb4a61e37",
            ),
            (
                Target::Native,
                "487abbd5e9c7d83e3308c36cdec6f469152b286cf147a2df21890b9f16197f08",
            ),
        ] {
            let catalog = catalog_for(target);
            let original = &catalog["operations"].as_array().unwrap()[..18];
            let bytes = serde_json::to_vec(original).unwrap();
            let digest = ring::digest::digest(&ring::digest::SHA256, &bytes);
            let actual: String = digest
                .as_ref()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            assert_eq!(actual, expected, "legacy {target:?} declarations changed");
        }
    }

    #[test]
    fn candidate_metadata_declarations_are_indexed_reads_for_both_targets() {
        let expected = json!([
            {"name":"suzaku.candidates.kind","parameters":{"index":"integer"},"result":"string","capability":"suzaku.read"},
            {"name":"suzaku.candidates.source","parameters":{"index":"integer"},"result":"string","capability":"suzaku.read"},
            {"name":"suzaku.candidates.weight","parameters":{"index":"integer"},"result":"integer","capability":"suzaku.read"}
        ]);
        for target in [Target::Local, Target::Native] {
            let catalog = catalog_for(target);
            let operations = catalog["operations"].as_array().unwrap();
            assert_eq!(
                operations.len(),
                if target == Target::Native { 29 } else { 27 }
            );
            assert_eq!(&operations[18..21], expected.as_array().unwrap());
            for name in [
                "suzaku.candidates.kind",
                "suzaku.candidates.source",
                "suzaku.candidates.weight",
            ] {
                let operation = find(name).unwrap();
                assert!(operation.available_for(target));
                assert!(!operation.mutates);
                assert_eq!(operation.capability, Capability::Read);
            }
        }
    }

    #[test]
    fn fenced_additions_preserve_all_twenty_one_existing_target_declarations() {
        for (target, expected) in [
            (
                Target::Local,
                "25318b0b35b8b7b875854178322d8a90555023b9b67b8782707a474f69c9541a",
            ),
            (
                Target::Native,
                "af6db182cdcebba7038a21494bba194c44d648ce59b65f9ee7f936b840a66dd9",
            ),
        ] {
            let catalog = catalog_for(target);
            let original = &catalog["operations"].as_array().unwrap()[..21];
            let bytes = serde_json::to_vec(original).unwrap();
            let digest = ring::digest::digest(&ring::digest::SHA256, &bytes);
            let actual = digest
                .as_ref()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            assert_eq!(actual, expected, "legacy {target:?} declarations changed");
        }
    }

    #[test]
    fn fenced_candidate_reads_append_exact_read_only_declarations_for_both_targets() {
        let expected = json!([
            {"name":"suzaku.candidates.list_at","parameters":{"revision":"integer"},"result":"string_list","capability":"suzaku.read"},
            {"name":"suzaku.candidates.kind_at","parameters":{"index":"integer","revision":"integer"},"result":"string","capability":"suzaku.read"},
            {"name":"suzaku.candidates.source_at","parameters":{"index":"integer","revision":"integer"},"result":"string","capability":"suzaku.read"},
            {"name":"suzaku.candidates.weight_at","parameters":{"index":"integer","revision":"integer"},"result":"integer","capability":"suzaku.read"}
        ]);
        for target in [Target::Local, Target::Native] {
            let catalog = catalog_for(target);
            let operations = catalog["operations"].as_array().unwrap();
            assert_eq!(
                operations.len(),
                if target == Target::Native { 29 } else { 27 }
            );
            assert_eq!(&operations[21..25], expected.as_array().unwrap());
            for declaration in expected.as_array().unwrap() {
                let spec = find(declaration["name"].as_str().unwrap()).unwrap();
                assert!(!spec.mutates);
                assert_eq!(spec.capability, Capability::Read);
            }
        }
    }

    #[test]
    fn fenced_coverage_distinguishes_revision_checks_from_mutation() {
        let description = coverage();
        for operation in OPERATIONS {
            let entry = description["operations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["name"] == operation.name)
                .unwrap();
            assert_eq!(
                entry["requires_revision"],
                operation.parameters.contains(&("revision", "integer"))
            );
            assert_eq!(entry["mutates"], operation.mutates);
        }
    }

    #[test]
    fn registry_is_unique_bounded_and_mutations_are_revision_fenced() {
        assert_eq!(OPERATIONS.len(), 43);
        assert_eq!(
            OPERATIONS
                .iter()
                .filter(|op| !matches!(op.id, OperationId::Keyboard(_)))
                .count(),
            37
        );
        let mut names = HashSet::new();
        let mut ids = HashSet::new();
        let scalar_types = [
            "integer",
            "string",
            "boolean",
            "none",
            "optional_string",
            "string_list",
        ];
        for operation in OPERATIONS {
            assert!(names.insert(operation.name));
            assert!(ids.insert(operation.id));
            assert_ne!(
                operation.local || operation.native,
                operation.available_for(Target::Settings)
                    || operation.available_for(Target::Keyboard)
            );
            assert!(operation.parameters.len() <= 8);
            assert!(scalar_types.contains(&operation.result));
            let mut parameters = HashSet::new();
            for (name, value_type) in operation.parameters {
                assert!(parameters.insert(*name));
                assert!(scalar_types.contains(value_type));
                if *name == "revision" {
                    assert_eq!(*value_type, "integer");
                }
            }
            assert!(!operation.mutates || operation.requires_revision());
            assert_eq!(
                operation.requires_revision(),
                operation.parameters.contains(&("revision", "integer"))
            );
            assert_eq!(
                operation.requires_revision() && !operation.mutates,
                matches!(
                    operation.id,
                    OperationId::CandidatesListAt
                        | OperationId::CandidatesKindAt
                        | OperationId::CandidatesSourceAt
                        | OperationId::CandidatesWeightAt
                )
            );
            assert_eq!(operation.mutates, operation.capability != Capability::Read);
            assert_eq!(find(operation.name).unwrap().id, operation.id);
        }
        assert!(find("system.shell").is_none());
        assert!(find("suzaku.unknown").is_none());
    }

    #[test]
    fn target_catalogs_are_exact_and_never_advertise_unsupported_handlers() {
        for (target, count) in [
            (Target::Local, 27),
            (Target::Native, 29),
            (Target::Settings, 5),
            (Target::Keyboard, 7),
        ] {
            let catalog = catalog_for(target);
            assert_eq!(catalog.as_object().unwrap().len(), 3);
            assert_eq!(catalog["schema_version"], 1);
            assert_eq!(catalog["profile"], "lese.operations");
            let operations = catalog["operations"].as_array().unwrap();
            assert_eq!(operations.len(), count);
            assert!(operations.len() <= 32);
            for declaration in operations {
                let object = declaration.as_object().unwrap();
                assert_eq!(object.len(), 4);
                for field in ["name", "parameters", "result", "capability"] {
                    assert!(object.contains_key(field));
                }
                assert!(
                    find(declaration["name"].as_str().unwrap())
                        .unwrap()
                        .available_for(target)
                );
            }
        }
        for name in [
            "suzaku.language.set",
            "suzaku.languages.list",
            "suzaku.prediction.status",
        ] {
            let operation = find(name).unwrap();
            assert!(operation.local);
            assert!(!operation.native);
        }
        for name in [
            "suzaku.candidates.adopt",
            "suzaku.candidates.page_next",
            "suzaku.candidates.page_previous",
            "suzaku.draft.backspace",
            "suzaku.composition.continue",
        ] {
            let operation = find(name).unwrap();
            assert!(!operation.local);
            assert!(operation.native);
        }
    }

    #[test]
    fn coverage_is_separate_and_derived_from_the_same_specs() {
        let description = coverage();
        assert_eq!(description["kind"], "suzaku_leselang_coverage");
        assert_eq!(description["targets"]["local"]["operation_count"], 27);
        assert_eq!(description["targets"]["native"]["operation_count"], 29);
        assert_eq!(description["targets"]["settings"]["operation_count"], 5);
        assert_eq!(description["targets"]["keyboard"]["operation_count"], 7);
        let operations = description["operations"].as_array().unwrap();
        assert_eq!(operations.len(), OPERATIONS.len());
        for (description, operation) in operations.iter().zip(OPERATIONS) {
            assert_eq!(description["name"], operation.name);
            assert_eq!(description["mutates"], operation.mutates);
            assert_eq!(
                description["requires_revision"],
                operation.requires_revision()
            );
            assert_eq!(description["local"], operation.local);
            assert_eq!(description["native"], operation.native);
            assert_eq!(
                description["settings"],
                operation.available_for(Target::Settings)
            );
            assert_eq!(
                description["keyboard"],
                operation.available_for(Target::Keyboard)
            );
        }
    }
}
