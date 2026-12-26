//! Shared admission policy for isolated and explicitly bound native hosts.
//!
//! Discovery, target availability, grants, argument types and revision fences
//! have the same order for all targets. Native observation/pending barriers
//! and mutation execution remain with their owners, including revision overflow.

use super::registry::{Capability, OperationSpec, Target, find};
use serde_json::Value;
use std::collections::HashSet;

pub(super) const GRANTS: [&str; 3] = [
    Capability::Read.as_str(),
    Capability::Edit.as_str(),
    Capability::Language.as_str(),
];

pub(super) fn validate_grants(grants: &[String]) -> Result<HashSet<String>, &'static str> {
    validate_grants_for(grants, &GRANTS)
}

pub(super) const SETTINGS_GRANTS: [&str; 4] = [
    Capability::Read.as_str(),
    Capability::Completion.as_str(),
    Capability::Language.as_str(),
    Capability::Translation.as_str(),
];

pub(super) const KEYBOARD_GRANTS: [&str; 2] =
    [Capability::Read.as_str(), Capability::Keyboard.as_str()];

pub(super) fn validate_grants_for(
    grants: &[String],
    allowed: &[&str],
) -> Result<HashSet<String>, &'static str> {
    let mut result = HashSet::new();
    for grant in grants {
        if !allowed.contains(&grant.as_str()) || !result.insert(grant.clone()) {
            return Err("invalid_grant");
        }
    }
    Ok(result)
}

/// Admit one operation without executing it or changing owner state.
pub(super) fn admit_operation(
    name: &str,
    arguments: &Value,
    target: Target,
    grants: &HashSet<String>,
    revision: u64,
) -> Result<&'static OperationSpec, &'static str> {
    let specification = find(name).ok_or("unknown_operation")?;
    if !specification.available_for(target) {
        return Err(match target {
            Target::Local => "operation_unavailable",
            Target::Native | Target::Settings | Target::Keyboard => {
                "operation_unavailable_for_target"
            }
        });
    }
    if !grants.contains(specification.capability.as_str()) {
        return Err("capability_denied");
    }
    checked_arguments(specification, arguments)?;
    if specification.requires_revision() && super::integer(&arguments["revision"])? != revision {
        return Err("stale_revision");
    }
    Ok(specification)
}

fn checked_arguments(spec: &OperationSpec, arguments: &Value) -> Result<(), &'static str> {
    let keys: Vec<_> = spec.parameters.iter().map(|(name, _)| *name).collect();
    super::exact(arguments, &keys)?;
    for (name, kind) in spec.parameters {
        match *kind {
            "integer" => {
                super::integer(&arguments[*name])?;
            }
            "string"
                if arguments[*name]
                    .as_str()
                    .is_some_and(|value| value.len() <= 4096) => {}
            "string" => {
                return Err(match *name {
                    "text" => "invalid_draft",
                    "language" => "unsupported_language",
                    _ => "invalid_argument_type",
                });
            }
            _ => return Err("invalid_argument_type"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::leselang::registry::OperationId;
    use serde_json::json;

    fn grants(values: &[&str]) -> HashSet<String> {
        validate_grants(
            &values
                .iter()
                .map(|value| (*value).into())
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }

    #[test]
    fn grants_accept_exact_capabilities_without_inferred_authority() {
        assert!(validate_grants(&[]).unwrap().is_empty());
        for capability in GRANTS {
            let accepted = grants(&[capability]);
            assert_eq!(accepted.len(), 1);
            assert!(accepted.contains(capability));
        }
        let all = grants(&GRANTS);
        assert_eq!(all.len(), GRANTS.len());
    }

    #[test]
    fn grants_reject_unknown_values_and_duplicates() {
        for values in [
            vec!["*"],
            vec![""],
            vec!["SUZAKU.READ"],
            vec!["suzaku.read "],
            vec![GRANTS[0], GRANTS[0]],
            vec![GRANTS[0], GRANTS[1], GRANTS[0]],
        ] {
            let values: Vec<String> = values.into_iter().map(str::to_owned).collect();
            assert_eq!(validate_grants(&values), Err("invalid_grant"));
        }
    }

    #[test]
    fn admission_preserves_lookup_target_and_capability_error_precedence() {
        for (target, operation, arguments, allowed, expected) in [
            (
                Target::Local,
                "suzaku.unknown",
                Value::Null,
                &[][..],
                "unknown_operation",
            ),
            (
                Target::Local,
                "suzaku.candidates.adopt",
                Value::Null,
                &[][..],
                "operation_unavailable",
            ),
            (
                Target::Native,
                "suzaku.language.set",
                Value::Null,
                &[][..],
                "operation_unavailable_for_target",
            ),
            (
                Target::Local,
                "suzaku.draft.clear",
                Value::Null,
                &[][..],
                "capability_denied",
            ),
            (
                Target::Native,
                "suzaku.draft.clear",
                json!({"revision":"00"}),
                &[GRANTS[0]][..],
                "capability_denied",
            ),
        ] {
            let accepted = grants(allowed);
            assert_eq!(
                admit_operation(operation, &arguments, target, &accepted, 0).map(|spec| spec.id),
                Err(expected),
                "{target:?}: {operation}"
            );
        }
    }

    #[test]
    fn admission_validates_exact_arguments_and_types_before_revision_fences() {
        let accepted = grants(&GRANTS);
        for target in [Target::Local, Target::Native] {
            for (operation, arguments, expected) in [
                ("suzaku.draft.clear", Value::Null, "invalid_object"),
                (
                    "suzaku.draft.clear",
                    json!({"revision":"1", "extra":true}),
                    "invalid_fields",
                ),
                (
                    "suzaku.draft.replace",
                    json!({"revision":"1", "text":null}),
                    "invalid_draft",
                ),
                (
                    "suzaku.candidates.kind_at",
                    json!({"revision":"1", "index":"00"}),
                    "invalid_integer",
                ),
                (
                    "suzaku.candidates.kind_at",
                    json!({"revision":"1", "index":"0"}),
                    "stale_revision",
                ),
                (
                    "suzaku.candidates.list_at",
                    json!({"revision":"00"}),
                    "invalid_integer",
                ),
            ] {
                assert_eq!(
                    admit_operation(operation, &arguments, target, &accepted, 0)
                        .map(|spec| spec.id),
                    Err(expected),
                    "{target:?}: {operation} {arguments}"
                );
            }
        }
    }

    #[test]
    fn admission_preserves_revision_fences_and_leaves_overflow_with_mutation_owners() {
        let accepted = grants(&GRANTS);
        for target in [Target::Local, Target::Native] {
            for (name, arguments, revision, id, mutates) in [
                (
                    "suzaku.candidates.list",
                    json!({}),
                    u64::MAX,
                    OperationId::CandidatesList,
                    false,
                ),
                (
                    "suzaku.candidates.list_at",
                    json!({"revision":u64::MAX.to_string()}),
                    u64::MAX,
                    OperationId::CandidatesListAt,
                    false,
                ),
                (
                    "suzaku.draft.clear",
                    json!({"revision":u64::MAX.to_string()}),
                    u64::MAX,
                    OperationId::DraftClear,
                    true,
                ),
            ] {
                let specification =
                    admit_operation(name, &arguments, target, &accepted, revision).unwrap();
                assert_eq!(specification.id, id);
                assert_eq!(specification.mutates, mutates);
            }
            assert_eq!(
                admit_operation(
                    "suzaku.draft.clear",
                    &json!({"revision":"0"}),
                    target,
                    &accepted,
                    u64::MAX,
                )
                .map(|spec| spec.id),
                Err("stale_revision")
            );
        }
    }
}
