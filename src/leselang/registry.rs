//! One typed registry for discovery, authority and operation dispatch.
//!
//! Worker catalogs contain only the four fields admitted by the upstream
//! scalar protocol. Target coverage is intentionally a separate description:
//! discovering an operation does not grant its capability or attach a host.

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Local,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    Read,
    Edit,
    Language,
}

impl Capability {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "suzaku.read",
            Self::Edit => "suzaku.edit",
            Self::Language => "suzaku.language",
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
        }
    }

    fn declaration(&self) -> Value {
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
                "local": operation.local,
                "native": operation.native,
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
    fn registry_is_unique_bounded_and_mutations_are_revision_fenced() {
        assert_eq!(OPERATIONS.len(), 21);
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
            assert!(operation.local || operation.native);
            assert!(operation.parameters.len() <= 8);
            assert!(scalar_types.contains(&operation.result));
            let mut parameters = HashSet::new();
            for (name, value_type) in operation.parameters {
                assert!(parameters.insert(*name));
                assert!(scalar_types.contains(value_type));
            }
            assert_eq!(
                operation.mutates,
                operation.parameters.contains(&("revision", "integer"))
            );
            assert_eq!(operation.mutates, operation.capability != Capability::Read);
            assert_eq!(find(operation.name).unwrap().id, operation.id);
        }
        assert!(find("system.shell").is_none());
        assert!(find("suzaku.unknown").is_none());
    }

    #[test]
    fn target_catalogs_are_exact_and_never_advertise_unsupported_handlers() {
        for target in [Target::Local, Target::Native] {
            let catalog = catalog_for(target);
            assert_eq!(catalog.as_object().unwrap().len(), 3);
            assert_eq!(catalog["schema_version"], 1);
            assert_eq!(catalog["profile"], "lese.operations");
            let operations = catalog["operations"].as_array().unwrap();
            assert_eq!(operations.len(), 18);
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
        assert_eq!(description["targets"]["local"]["operation_count"], 18);
        assert_eq!(description["targets"]["native"]["operation_count"], 18);
        let operations = description["operations"].as_array().unwrap();
        assert_eq!(operations.len(), OPERATIONS.len());
        for (description, operation) in operations.iter().zip(OPERATIONS) {
            assert_eq!(description["name"], operation.name);
            assert_eq!(description["mutates"], operation.mutates);
            assert_eq!(description["local"], operation.local);
            assert_eq!(description["native"], operation.native);
        }
    }
}
