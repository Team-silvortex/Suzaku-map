//! Opt-in consumer of LeseLang's official `lese.operations` worker-v4 protocol.
//!
//! Each run owns an isolated draft or settings preview. It never attaches to desktop input,
//! installs a model, persists preferences, or grants system/commit operations.
//! The explicitly selected evaluator is trusted executable code, not a sandbox.

mod authority;
mod discovery;
pub mod interface;
pub mod keyboard;
pub mod native;
#[cfg(target_os = "linux")]
pub mod native_session;
pub mod registry;
pub mod settings;
mod strict_json;
mod transport;
mod worker_options;

use crate::ime::{EngineConfig, XRTabletImeEngine};
use crate::languages::BuiltinLanguage;
use registry::{OperationId, Target};
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

pub use discovery::worker_check;
pub use worker_options::{CompileDiagnostics, WorkerOptions};

pub const MAX_SOURCE_BYTES: usize = 16 * 1024;
pub const MAX_DRAFT_BYTES: usize = 1024;
pub const MAX_TASK_ARGUMENTS: usize = 8;
pub const MAX_TASK_ARGUMENT_BYTES: usize = 4096;
pub const MAX_TASK_ARGUMENT_TOTAL_BYTES: usize = 16 * 1024;
const MAX_EFFECTS: u64 = 64;
const PROFILE: &str = "lese.operations";
#[cfg(test)]
use authority::GRANTS;

/// Caller-supplied local input and permissions, never inferred from script text.
pub struct RunOptions {
    pub language: String,
    pub draft: String,
    pub grants: Vec<String>,
    pub timeout: Duration,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            language: "en".into(),
            draft: String::new(),
            grants: vec![],
            timeout: Duration::from_secs(5),
        }
    }
}

/// Discoverable scalar declarations. Discovery does not grant execution rights.
pub fn catalog() -> Value {
    registry::catalog_for(Target::Local)
}

/// Coverage is separate from the evaluator's strict scalar declarations.
/// Native support never means that CLI automatically attaches to IBus.
/// Assistant flags describe compiled capabilities, not an attached target or grant.
pub fn coverage() -> Value {
    let mut coverage = registry::coverage();
    coverage["local_execution"] = json!("isolated_local");
    coverage["settings_execution"] = json!("isolated_settings_preview");
    coverage["keyboard_execution"] = json!("isolated_keyboard_preview");
    coverage["native_execution"] = json!(if cfg!(target_os = "linux") {
        "explicit_owner_queue; no CLI attachment"
    } else {
        "owner_bridge_only; no native transport"
    });
    coverage["native_queue"] = json!(cfg!(target_os = "linux"));
    coverage["native_default_attachment"] = json!(false);
    coverage["assistant_ui"] = json!(cfg!(feature = "gpu"));
    coverage["native_assistant_attachment"] =
        json!(cfg!(all(target_os = "linux", feature = "gpu")));
    coverage["assistant_model"] = json!(true);
    // The proposal surface has its own admission rules. Neither a native
    // target nor a worker declaration implies assistant eligibility.
    let proposals: Vec<_> = crate::assistant::operations::available_operations()
        .map(|spec| spec.name)
        .collect();
    coverage["assistant_proposals"] =
        json!({"operation_count": proposals.len(), "operations": proposals});
    let mobile: Vec<_> = crate::assistant::operations::keyboard_operations()
        .map(|spec| spec.name)
        .collect();
    coverage["android_keyboard_proposals"] = json!({
        "operation_count": mobile.len(), "operations": mobile,
        "review_required": true, "device_attached": false
    });
    coverage["keyboard_settings"] = Value::Object(
        registry::OPERATIONS
            .iter()
            .filter_map(|spec| {
                let OperationId::Keyboard(setting) = spec.id else {
                    return None;
                };
                Some((
                    spec.name.into(),
                    json!({
                        "command": format!("/{}", setting.command()),
                        "command_arguments": setting.fields().collect::<Vec<_>>(),
                        "arguments": setting.shape()
                    }),
                ))
            })
            .collect(),
    );
    coverage["native_cli_scripts"] = json!(false);
    coverage
}

/// Run once against an explicitly chosen local worker, without a shell or retry.
/// Only a successful worker exit, EOF and a validated report publish the result.
/// On failure all local state is discarded; no external effects are registered.
pub fn run(worker: &Path, source: &str, options: RunOptions) -> Result<Value, String> {
    run_with_arguments(worker, source, options, vec![])
}

/// Run an isolated task with named string data, separate from source and grants.
/// The original `run` entry point and `RunOptions` remain compatible.
pub fn run_with_arguments(
    worker: &Path,
    source: &str,
    options: RunOptions,
    arguments: Vec<(String, String)>,
) -> Result<Value, String> {
    run_configured(worker, source, options, arguments, WorkerOptions::default())
}

/// Opt into worker extensions for this draft only, without changing RunOptions.
pub fn run_configured(
    worker: &Path,
    source: &str,
    options: RunOptions,
    arguments: Vec<(String, String)>,
    features: WorkerOptions,
) -> Result<Value, String> {
    let task = prepare_task(source, options.timeout, arguments, features)?;
    let mut host = LocalHost::new(&options)?;
    let (report, profile) = evaluate(worker, task, Target::Local, &options.grants, |request| {
        host.dispatch(request)
    })?;
    let mut result = host.report(report)?;
    if let Some(sample) = profile {
        result["worker_profile"] = sample;
    }
    Ok(result)
}

/// Evaluate only the settings catalog in a fresh standard-mode preview.
/// No real configuration is loaded, exposed or persisted, even on success.
pub fn preview_settings(
    worker: &Path,
    source: &str,
    grants: &[String],
    timeout: Duration,
    arguments: Vec<(String, String)>,
) -> Result<Value, String> {
    preview_settings_configured(
        worker,
        source,
        grants,
        timeout,
        arguments,
        WorkerOptions::default(),
    )
}

/// Use the same opt-in worker features under the isolated settings policy.
pub fn preview_settings_configured(
    worker: &Path,
    source: &str,
    grants: &[String],
    timeout: Duration,
    arguments: Vec<(String, String)>,
    features: WorkerOptions,
) -> Result<Value, String> {
    let task = prepare_task(source, timeout, arguments, features)?;
    authority::validate_grants_for(grants, &authority::SETTINGS_GRANTS)?;
    let mut state =
        settings::SettingsPreview::new(crate::prediction::PredictionOutput::default(), 0);
    let (report, profile) = evaluate(worker, task, Target::Settings, grants, |request| {
        let name = request["operation"].as_str().ok_or("unknown_operation")?;
        state.dispatch(name, &request["arguments"], grants)
    })?;
    let mut result = json!({
        "schema_version":1, "kind":"suzaku_leselang_run", "mode":"isolated_settings_preview",
        "revision":state.revision().to_string(), "completion_mode":state.mode().mode_id(),
        "input_language":state.input_language().map(BuiltinLanguage::id),
        "translation_target":state.translation_target().map(|target| target.id()),
        "effects":report["effects"], "evaluator":report, "persisted":false,
    });
    if let Some(sample) = profile {
        result["worker_profile"] = sample;
    }
    Ok(result)
}

struct PreparedTask<'a> {
    source: &'a str,
    deadline: Instant,
    arguments: Value,
    features: WorkerOptions,
}

fn prepare_task(
    source: &str,
    timeout: Duration,
    arguments: Vec<(String, String)>,
    features: WorkerOptions,
) -> Result<PreparedTask<'_>, String> {
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or("invalid_timeout")?;
    if !(Duration::from_millis(100)..=Duration::from_secs(10)).contains(&timeout) {
        return Err("invalid_timeout".into());
    }
    if source.len() > MAX_SOURCE_BYTES || source.contains('\0') {
        return Err("invalid_source".into());
    }
    Ok(PreparedTask {
        source,
        deadline,
        arguments: task_arguments(arguments)?,
        features,
    })
}

fn evaluate(
    worker: &Path,
    task: PreparedTask<'_>,
    target: Target,
    grants: &[String],
    mut dispatch: impl FnMut(&Value) -> Result<Value, &'static str>,
) -> Result<(Value, Option<Value>), String> {
    let PreparedTask {
        source,
        deadline,
        arguments,
        features,
    } = task;
    let window = match target {
        Target::Local => "suzaku_local",
        Target::Settings => "suzaku_settings_preview",
        Target::Keyboard => "suzaku_keyboard_preview",
        Target::Native => return Err("operation_unavailable_for_target".into()),
    };
    let mut random = [0_u8; 32];
    SystemRandom::new()
        .fill(&mut random)
        .map_err(|_| "scope_randomness_unavailable")?;
    let scope_id: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let scope = json!({"window":window,"epoch":scope_id,"session":scope_id});
    let mut start = json!({
        "agent_worker_version":4,"kind":"start","profile":PROFILE,
        "scope":scope,"source":source,"arguments":arguments,
        "operations":registry::catalog_for(target)["operations"],"grants":grants
    });
    let mut worker = features.open(worker, target, deadline, &mut start)?;
    before_deadline(deadline)?;
    send(&mut worker, &start)?;
    let mut challenges = HashSet::new();
    let mut effects = 0;
    loop {
        before_deadline(deadline)?;
        let frame = worker.receive()?.ok_or("missing_worker_report")?;
        let mut frame_value = strict_json::parse(&frame)?;
        match frame_value.get("kind").and_then(Value::as_str) {
            Some("request") => {
                if frame.len() >= 64 * 1024 {
                    return Err("oversized_worker_request".into());
                }
                exact(
                    &frame_value,
                    &["agent_worker_version", "kind", "challenge", "request"],
                )?;
                version(&frame_value)?;
                let challenge = frame_value["challenge"]
                    .as_str()
                    .ok_or("invalid_challenge")?;
                if challenge.len() != 64
                    || !challenge
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    || !challenges.insert(challenge.to_owned())
                {
                    return Err("invalid_challenge".into());
                }
                let request = &frame_value["request"];
                validate_request(request, &scope, effects + 1)?;
                before_deadline(deadline)?;
                let operation_deadline = (Instant::now()
                    + Duration::from_millis(request["budget_ms"].as_u64().unwrap()))
                .min(deadline);
                let outcome = dispatch(request);
                let (status, value, error) = match &outcome {
                    Ok(value) => ("ok", value.clone(), Value::Null),
                    Err(code) => ("rejected", Value::Null, json!(code)),
                };
                let reply = json!({
                    "agent_worker_version":4,"kind":"reply","challenge":challenge,
                    "reply":{
                        "transport_version":1,"window":scope["window"],
                        "epoch":scope["epoch"],"session":scope["session"],
                        "request_id":request["request_id"],"status":status,"value":value,"error":error
                    }
                });
                before_deadline(operation_deadline)?;
                let frame = serde_json::to_vec(&reply).map_err(|_| "frame_encoding_failed")?;
                worker.send_before(&frame, operation_deadline)?;
                before_deadline(operation_deadline)?;
                outcome.map_err(str::to_owned)?;
                effects += 1;
            }
            Some("report") => {
                let profile = features.take_profile(&mut frame_value, effects);
                exact(
                    &frame_value,
                    &["agent_worker_version", "kind", "report_json"],
                )?;
                version(&frame_value)?;
                let text = frame_value["report_json"]
                    .as_str()
                    .ok_or("invalid_worker_report")?;
                if text.len() > 128 * 1024 {
                    return Err("oversized_worker_report".into());
                }
                let report = strict_json::parse(text.as_bytes())?;
                validate_report(&report, effects)?;
                worker.finish()?;
                before_deadline(deadline)?;
                return Ok((report, profile));
            }
            Some("error") => {
                return Err(features
                    .rejection(&mut frame_value, source, effects)?
                    .into());
            }
            _ => return Err("unexpected_worker_frame".into()),
        }
    }
}

fn send(worker: &mut transport::Worker, value: &Value) -> Result<(), String> {
    let frame = serde_json::to_vec(value).map_err(|_| "frame_encoding_failed")?;
    worker.send(&frame)
}

fn task_arguments(arguments: Vec<(String, String)>) -> Result<Value, String> {
    if arguments.len() > MAX_TASK_ARGUMENTS {
        return Err("invalid_task_arguments".into());
    }
    let mut values = serde_json::Map::new();
    let mut total_bytes = 0;
    for (name, value) in arguments {
        let valid_name = (1..=64).contains(&name.len())
            && name.bytes().enumerate().all(|(index, byte)| {
                byte == b'_' || byte.is_ascii_alphabetic() || (index > 0 && byte.is_ascii_digit())
            })
            && !matches!(name.as_str(), "fn" | "true" | "false" | "none" | "body")
            && !name.starts_with("_lese_");
        if !valid_name
            || value.len() > MAX_TASK_ARGUMENT_BYTES
            || value.contains('\0')
            || values.contains_key(&name)
        {
            return Err("invalid_task_arguments".into());
        }
        total_bytes += value.len();
        if total_bytes > MAX_TASK_ARGUMENT_TOTAL_BYTES {
            return Err("invalid_task_arguments".into());
        }
        values.insert(name, json!(value));
    }
    Ok(Value::Object(values))
}

fn before_deadline(deadline: Instant) -> Result<(), String> {
    if Instant::now() >= deadline {
        Err("worker_deadline".into())
    } else {
        Ok(())
    }
}

fn exact(value: &Value, keys: &[&str]) -> Result<(), &'static str> {
    let map = value.as_object().ok_or("invalid_object")?;
    if map.len() != keys.len() || !keys.iter().all(|key| map.contains_key(*key)) {
        return Err("invalid_fields");
    }
    Ok(())
}

fn version(frame: &Value) -> Result<(), &'static str> {
    if frame["agent_worker_version"].as_u64() != Some(4) {
        return Err("unsupported_worker_version");
    }
    Ok(())
}

fn validate_request(value: &Value, scope: &Value, next: u64) -> Result<(), &'static str> {
    exact(
        value,
        &[
            "transport_version",
            "window",
            "epoch",
            "session",
            "request_id",
            "budget_ms",
            "operation",
            "arguments",
        ],
    )?;
    if next > MAX_EFFECTS
        || value["transport_version"].as_u64() != Some(1)
        || value["request_id"].as_u64() != Some(next)
        || ["window", "epoch", "session"]
            .iter()
            .any(|key| value[*key] != scope[*key])
        || !matches!(value["budget_ms"].as_u64(), Some(1..=5000))
        || serde_json::to_vec(value)
            .map_err(|_| "invalid_request")?
            .len()
            > 32 * 1024
    {
        return Err("invalid_request_identity_or_budget");
    }
    Ok(())
}

fn integer(value: &Value) -> Result<u64, &'static str> {
    let text = value.as_str().ok_or("invalid_integer")?;
    let number = text.parse::<u64>().map_err(|_| "invalid_integer")?;
    if number.to_string() != text {
        return Err("invalid_integer");
    }
    Ok(number)
}

fn scalar(value: &Value) -> Result<(), &'static str> {
    exact(value, &["type", "value"])?;
    let value_type = value["type"].as_str().ok_or("invalid_scalar")?;
    let raw = &value["value"];
    match value_type {
        "integer" => {
            integer(raw)?;
        }
        "string" if raw.as_str().is_some_and(|s| s.len() <= 4096) => {}
        "boolean" if raw.is_boolean() => {}
        "none" if raw.is_null() => {}
        "optional_string" if raw.is_null() || raw.as_str().is_some_and(|s| s.len() <= 4096) => {}
        "string_list" => {
            let items = raw.as_array().ok_or("invalid_scalar")?;
            if items.len() > 64
                || items.iter().any(|v| v.as_str().is_none())
                || items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::len)
                    .sum::<usize>()
                    > 4096
            {
                return Err("invalid_scalar");
            }
        }
        _ => return Err("invalid_scalar"),
    }
    Ok(())
}

fn validate_report(value: &Value, effects: u64) -> Result<(), &'static str> {
    exact(
        value,
        &[
            "schema_version",
            "kind",
            "profile",
            "result",
            "effects",
            "fuel_remaining",
        ],
    )?;
    if value["schema_version"].as_u64() != Some(1)
        || value["kind"] != "operation_task_run"
        || value["profile"] != PROFILE
        || value["effects"].as_u64() != Some(effects)
        || !matches!(value["fuel_remaining"].as_u64(), Some(0..=10000))
    {
        return Err("invalid_worker_report");
    }
    scalar(&value["result"])
}

fn valid_draft(text: &str) -> Result<(), &'static str> {
    if text.len() > MAX_DRAFT_BYTES
        || text.chars().count() > 256
        || text.chars().any(char::is_control)
    {
        return Err("invalid_draft");
    }
    Ok(())
}

struct LocalHost {
    engine: XRTabletImeEngine,
    // Only the spelling replaced by the most recent adoption in this run.
    adoption_undo: Option<String>,
    revision: u64,
    effects: u64,
    grants: HashSet<String>,
}

impl LocalHost {
    fn new(options: &RunOptions) -> Result<Self, String> {
        valid_draft(&options.draft)?;
        let language = BuiltinLanguage::resolve(&options.language).ok_or("unsupported_language")?;
        let grants = authority::validate_grants(&options.grants)?;
        let mut engine = XRTabletImeEngine::new(EngineConfig {
            default_language: language.id().into(),
            ..EngineConfig::default()
        });
        engine.seed(&options.draft);
        Ok(Self {
            engine,
            adoption_undo: None,
            revision: 0,
            effects: 0,
            grants,
        })
    }

    fn candidates(&self) -> Result<Value, &'static str> {
        let values: Vec<_> = self
            .engine
            .candidates()
            .iter()
            .map(|c| c.text.as_str())
            .collect();
        if values.len() > 64
            || values.iter().map(|s| s.len()).sum::<usize>() > 4096
            || values.iter().any(|s| s.chars().any(char::is_control))
        {
            return Err("oversized_local_candidates");
        }
        Ok(json!(values))
    }

    fn dispatch(&mut self, request: &Value) -> Result<Value, &'static str> {
        let operation = request["operation"].as_str().ok_or("unknown_operation")?;
        let arguments = &request["arguments"];
        let declaration = authority::admit_operation(
            operation,
            arguments,
            Target::Local,
            &self.grants,
            self.revision,
        )?;
        let next_revision = if declaration.mutates {
            self.revision.checked_add(1).ok_or("revision_exhausted")?
        } else {
            self.revision
        };
        let result = match declaration.id {
            OperationId::Revision => json!(self.revision.to_string()),
            OperationId::DraftRead => json!(self.engine.snapshot().draft_text),
            OperationId::SeedRead => json!(self.engine.snapshot().seed_text),
            OperationId::LanguageRead => json!(self.engine.snapshot().active_language),
            OperationId::LanguagesList => json!(self.engine.available_languages()),
            OperationId::CompositionMode => json!(if self.engine.snapshot().seed_text.is_empty() {
                "idle"
            } else {
                "composing"
            }),
            OperationId::PredictionStatus => json!(match self.engine.prediction_status() {
                crate::ime::PredictionStatus::Disabled => "disabled",
                crate::ime::PredictionStatus::Idle => "idle",
                crate::ime::PredictionStatus::Pending => "pending",
                crate::ime::PredictionStatus::Ready => "ready",
                crate::ime::PredictionStatus::Unavailable => "unavailable",
            }),
            OperationId::CandidatesList | OperationId::CandidatesListAt => self.candidates()?,
            OperationId::CandidatesCount => json!(self.engine.candidates().len().to_string()),
            OperationId::CandidatesKind
            | OperationId::CandidatesSource
            | OperationId::CandidatesWeight
            | OperationId::CandidatesKindAt
            | OperationId::CandidatesSourceAt
            | OperationId::CandidatesWeightAt => {
                let index = usize::try_from(integer(&arguments["index"])?)
                    .map_err(|_| "invalid_candidate_index")?;
                let candidate = self
                    .engine
                    .candidates()
                    .get(index)
                    .ok_or("invalid_candidate_index")?;
                match declaration.id {
                    OperationId::CandidatesKind | OperationId::CandidatesKindAt => {
                        json!(candidate.kind.id())
                    }
                    OperationId::CandidatesSource | OperationId::CandidatesSourceAt => {
                        json!(candidate.source.id())
                    }
                    // Match the existing native host's presentation weight.
                    // This is a bounded ranking weight, not a probability.
                    OperationId::CandidatesWeight | OperationId::CandidatesWeightAt => {
                        json!((candidate.score.clamp(0.0, 100.0).round() as u8).to_string())
                    }
                    _ => unreachable!(),
                }
            }
            OperationId::CandidatesSelected => {
                if self.engine.candidates().is_empty() {
                    return Err("no_candidates");
                }
                json!(self.engine.snapshot().selected_index.to_string())
            }
            OperationId::DraftReplace => {
                let text = arguments["text"].as_str().ok_or("invalid_draft")?;
                valid_draft(text)?;
                self.engine.seed(text);
                json!(next_revision.to_string())
            }
            OperationId::DraftAppend => {
                let fragment = arguments["text"].as_str().ok_or("invalid_draft")?;
                valid_draft(fragment)?;
                let mut text = self.engine.snapshot().seed_text;
                text.push_str(fragment);
                valid_draft(&text)?;
                self.engine.seed(&text);
                json!(next_revision.to_string())
            }
            OperationId::DraftClear => {
                self.engine.seed("");
                json!(next_revision.to_string())
            }
            OperationId::DraftDeleteLast => {
                let mut text = self.engine.snapshot().seed_text;
                text.pop().ok_or("empty_draft")?;
                self.engine.seed(&text);
                json!(next_revision.to_string())
            }
            OperationId::LanguageSet => {
                let language = arguments["language"]
                    .as_str()
                    .and_then(BuiltinLanguage::resolve)
                    .ok_or("unsupported_language")?;
                self.engine.set_language(language.id());
                json!(next_revision.to_string())
            }
            OperationId::CandidatesSelect => {
                let index = usize::try_from(integer(&arguments["index"])?)
                    .map_err(|_| "invalid_candidate_index")?;
                if index >= self.engine.candidates().len() {
                    return Err("invalid_candidate_index");
                }
                self.engine.select_candidate(index);
                json!(next_revision.to_string())
            }
            OperationId::CandidatesAdoptSelected => {
                // Keep the full replacement, including any already composed prefix.
                let text = self
                    .engine
                    .selected_completion_text(false)
                    .ok_or("no_candidates")?;
                valid_draft(text)?;
                let previous = self.engine.snapshot().seed_text;
                if text != previous {
                    let replacement = text.to_owned();
                    self.engine.seed(replacement);
                    self.adoption_undo = Some(previous);
                }
                json!(next_revision.to_string())
            }
            OperationId::CandidatesUndoAdoption => {
                let previous = self.adoption_undo.take().ok_or("no_adoption")?;
                self.engine.seed(previous);
                json!(next_revision.to_string())
            }
            OperationId::CandidatesNext | OperationId::CandidatesPrevious => {
                if self.engine.candidates().is_empty() {
                    return Err("no_candidates");
                }
                let current = self.engine.snapshot().selected_index;
                let next = if declaration.id == OperationId::CandidatesNext {
                    current
                        .checked_add(1)
                        .filter(|index| *index < self.engine.candidates().len())
                } else {
                    current.checked_sub(1)
                }
                .ok_or("selection_boundary")?;
                self.engine.select_candidate(next);
                json!(next_revision.to_string())
            }
            OperationId::CandidatesAdopt
            | OperationId::DraftBackspace
            | OperationId::CompositionContinue
            | OperationId::SettingsRevision
            | OperationId::CompletionRead
            | OperationId::CompletionSet
            | OperationId::CompletionTune
            | OperationId::Keyboard(_)
            | OperationId::CandidatesPageNext
            | OperationId::CandidatesPagePrevious
            | OperationId::InputLanguageSet
            | OperationId::TranslationPrepare => {
                return Err("operation_unavailable");
            }
        };
        // Reads and rejected edits do not consume the one-step undo.
        if declaration.mutates && declaration.id != OperationId::CandidatesAdoptSelected {
            self.adoption_undo = None;
        }
        self.revision = next_revision;
        self.effects += 1;
        Ok(result)
    }

    fn report(&self, evaluator: Value) -> Result<Value, String> {
        let snapshot = self.engine.snapshot();
        if !snapshot.committed_text.is_empty() || snapshot.draft_text.len() > 4096 {
            return Err("invalid_local_state".into());
        }
        Ok(json!({
            "schema_version":1,"kind":"suzaku_leselang_run","mode":"isolated_local",
            "revision":self.revision.to_string(),"language":snapshot.active_language,
            "seed":snapshot.seed_text,"draft":snapshot.draft_text,
            "selected_index":snapshot.selected_index,"candidates":self.candidates()?,
            "effects":self.effects,"evaluator":evaluator
        }))
    }
}

#[cfg(test)]
mod tests;
