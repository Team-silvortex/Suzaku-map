//! Portable Lese interface v1 projections and fixed, read-only task calls.
//! Only the application registry supplies names and signatures. No caller
//! text, argument or grant is interpolated into a program.
use serde_json::{Value, json};
use std::path::Path;

use super::{
    LocalHost, RunOptions, Target, WorkerOptions, evaluate, prepare_task,
    registry::{Capability, OPERATIONS, OperationId, OperationSpec},
    settings::SettingsPreview,
};
use crate::prediction::PredictionOutput;

struct ReadTask {
    id: &'static str,
    summary: &'static str,
    steps: Vec<&'static OperationSpec>,
}

// Zero named inputs. The only multi-step read consumes the exact revision
// returned by this host, rather than substituting a current revision later.
fn tasks(target: Target) -> impl Iterator<Item = ReadTask> {
    use OperationId::*;
    const READS: &[(&str, &str, &[OperationId])] = &[
        (
            "read_revision",
            "Read the current draft revision.",
            &[Revision],
        ),
        ("read_draft", "Read the displayed draft.", &[DraftRead]),
        ("read_seed", "Read the draft's input spelling.", &[SeedRead]),
        (
            "read_language",
            "Read the active input language.",
            &[LanguageRead],
        ),
        (
            "list_languages",
            "List the available input languages.",
            &[LanguagesList],
        ),
        (
            "read_composition_mode",
            "Read the composition mode.",
            &[CompositionMode],
        ),
        (
            "read_prediction_status",
            "Read the prediction status.",
            &[PredictionStatus],
        ),
        (
            "preview_candidates",
            "List candidates at the observed draft revision.",
            &[Revision, CandidatesListAt],
        ),
        (
            "count_candidates",
            "Count the current candidates.",
            &[CandidatesCount],
        ),
        (
            "selected_index",
            "Read the highlighted candidate index.",
            &[CandidatesSelected],
        ),
        (
            "read_settings_revision",
            "Read the settings preview revision.",
            &[SettingsRevision],
        ),
        (
            "read_completion_mode",
            "Read the completion mode in the settings preview.",
            &[CompletionRead],
        ),
    ];
    READS.iter().filter_map(move |&(id, summary, ids)| {
        let steps = ids
            .iter()
            .map(|id| {
                OPERATIONS.iter().find(|op| {
                    op.id == *id
                        && op.available_for(target)
                        && op.capability == Capability::Read
                        && !op.mutates
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(ReadTask { id, summary, steps })
    })
}

impl ReadTask {
    fn declaration(&self) -> Value {
        let steps: Vec<_> = self.steps.iter().map(|op| op.name).collect();
        json!({"id": self.id, "summary": self.summary, "steps": steps})
    }

    fn result_type(&self) -> &'static str {
        self.steps.last().expect("nonempty built-in task").result
    }

    fn source(&self) -> Result<String, &'static str> {
        match self.steps.as_slice() {
            [one] if one.parameters.is_empty() => Ok(format!("fn main() = {}()", one.name)),
            [first, second]
                if first.parameters.is_empty()
                    && second.parameters == [("revision", first.result)] =>
            {
                Ok(format!(
                    "fn main() = bind(_lese_0: {}(), body: {}(revision: _lese_0))",
                    first.name, second.name
                ))
            }
            _ => Err("invalid_task_binding"),
        }
    }
}

/// All bound operations, including writes, with a separate read-only task list.
/// Discovery requires no worker, grant or live connection.
pub fn descriptor(target: Target) -> Value {
    let operations: Vec<_> = OPERATIONS
        .iter()
        .filter(|op| op.available_for(target))
        .map(|op| {
            let mut declaration = op.declaration();
            declaration["effect"] = Value::from(if op.mutates { "write" } else { "read" });
            declaration
        })
        .collect();
    let tasks: Vec<_> = tasks(target).map(|task| task.declaration()).collect();
    json!({"schema_version":1, "profile":"lese.interface", "operations":operations, "tasks":tasks})
}

/// The task-only projection never conveys grants or an executable binding.
pub fn catalog(target: Target) -> Value {
    let tasks: Vec<_> = tasks(target)
        .map(|task| {
            let mut entry = task.declaration();
            entry["parameters"] = json!({});
            entry["result"] = Value::from(task.result_type());
            entry["capabilities"] = json!([Capability::Read.as_str()]);
            entry["effect"] = Value::from("read");
            entry
        })
        .collect();
    json!({"schema_version":1, "profile":"lese.tasks", "tasks":tasks})
}

fn binding(target: Target, id: &str, grants: &[String]) -> Result<ReadTask, &'static str> {
    if target == Target::Native {
        return Err("operation_unavailable_for_target");
    }
    let task = tasks(target)
        .find(|task| task.id == id)
        .ok_or("unknown_task")?;
    if grants != [Capability::Read.as_str()] {
        return Err("task_requires_read_only_grant");
    }
    Ok(task)
}

/// Reject an unsupported request before loading any draft file. This grants
/// no authority. Execution validates its own arguments again.
pub fn validate_invocation(
    target: Target,
    id: &str,
    grants: &[String],
) -> Result<(), &'static str> {
    binding(target, id, grants).map(|_| ())
}

/// Call a fixed task on a new isolated host. Native ownership cannot be
/// established by a CLI, a descriptor, a task ID or a worker declaration.
pub fn invoke(
    worker: &Path,
    target: Target,
    id: &str,
    options: RunOptions,
    features: WorkerOptions,
) -> Result<Value, String> {
    let mode = match target {
        Target::Local => "local",
        Target::Settings | Target::Keyboard => {
            if !options.draft.is_empty() || options.language != RunOptions::default().language {
                return Err("invalid_settings_input".into());
            }
            if target == Target::Settings {
                "settings"
            } else {
                "keyboard"
            }
        }
        Target::Native => return Err("operation_unavailable_for_target".into()),
    };
    let binding = binding(target, id, &options.grants)?;
    let source = binding.source()?;
    let task = prepare_task(&source, options.timeout, vec![], features)?;
    let mut local = (target == Target::Local)
        .then(|| LocalHost::new(&options))
        .transpose()?;
    let mut settings = SettingsPreview::new(PredictionOutput::default(), 0);
    let mut keyboard = super::keyboard::KeyboardPreview::default();
    let mut next = 0;
    let mut last = Value::Null;
    let (report, profile) = evaluate(worker, task, target, &options.grants, |request| {
        let op = binding.steps.get(next).ok_or("unexpected_task_step")?;
        let args = if next == 0 {
            json!({})
        } else {
            json!({"revision":last})
        };
        if request["operation"] != op.name || request["arguments"] != args {
            return Err("unexpected_task_step");
        }
        last = match &mut local {
            Some(host) => host.dispatch(request)?,
            None if target == Target::Keyboard => {
                keyboard.dispatch(op.name, &args, &options.grants)?
            }
            None => settings.dispatch(op.name, &args, &options.grants)?,
        };
        next += 1;
        Ok(last.clone())
    })?;
    // A structurally valid scalar report can still describe the wrong read.
    if next != binding.steps.len()
        || report["result"]["type"] != binding.result_type()
        || report["result"]["value"] != last
    {
        return Err("unverified_task_result".into());
    }
    let mut result = json!({
        "schema_version":1, "kind":"suzaku_leselang_task", "task":binding.id, "target":mode,
        "effects":report["effects"], "result":report["result"],
    });
    if let Some(sample) = profile {
        result["worker_profile"] = sample;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn portable_tasks_follow_the_same_declarations_and_do_not_bundle_writes() {
        for (target, count) in [
            (Target::Local, 10),
            (Target::Native, 8),
            (Target::Settings, 2),
            (Target::Keyboard, 1),
        ] {
            let descriptor = descriptor(target);
            let catalog = catalog(target);
            assert_eq!(descriptor["profile"], "lese.interface");
            assert_eq!(catalog["profile"], "lese.tasks");
            for document in [&descriptor, &catalog] {
                assert_eq!(document["schema_version"], 1);
                assert!(serde_json::to_vec(document).unwrap().len() <= 256 * 1024);
                assert_eq!(document["tasks"].as_array().unwrap().len(), count);
            }
            let mut ops = descriptor["operations"].clone();
            for item in ops.as_array_mut().unwrap() {
                let op = super::super::registry::find(item["name"].as_str().unwrap()).unwrap();
                let effect = item.as_object_mut().unwrap().remove("effect").unwrap();
                assert_eq!(effect, if op.mutates { "write" } else { "read" });
            }
            assert_eq!(
                ops,
                super::super::registry::catalog_for(target)["operations"]
            );
            let mut ids = HashSet::new();
            for (i, task) in tasks(target).enumerate() {
                assert!(ids.insert(task.id));
                assert!(!task.summary.trim().is_empty() && task.summary.len() <= 1024);
                assert!(
                    task.steps
                        .iter()
                        .all(|op| !op.mutates && op.available_for(target))
                );
                assert!(task.source().is_ok());
                let public = &catalog["tasks"][i];
                assert_eq!(public["id"], task.id);
                assert_eq!(public["effect"], "read");
                assert_eq!(public["steps"], descriptor["tasks"][i]["steps"]);
                assert_eq!(public["capabilities"], json!(["suzaku.read"]));
                assert_eq!(public["parameters"], json!({}));
            }
        }
    }

    #[test]
    fn fenced_list_passes_the_revision_unchanged_in_the_upstream_task_form() {
        for target in [Target::Local, Target::Native] {
            let task = tasks(target)
                .find(|task| task.id == "preview_candidates")
                .unwrap();
            assert_eq!(
                task.source().unwrap(),
                "fn main() = bind(_lese_0: suzaku.revision(), body: suzaku.candidates.list_at(revision: _lese_0))"
            );
        }
    }
}
