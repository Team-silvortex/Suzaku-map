//! Opt-in consumer of LeseLang's official `lese.operations` worker-v4 protocol.
//!
//! Each run owns an isolated, local-only IME. It never attaches to desktop input,
//! installs a model, persists preferences, or grants system/commit operations.
//! The explicitly selected evaluator is trusted executable code, not a sandbox.

mod strict_json;
mod transport;

use crate::ime::{EngineConfig, XRTabletImeEngine};
use crate::languages::BuiltinLanguage;
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

pub const MAX_SOURCE_BYTES: usize = 16 * 1024;
pub const MAX_DRAFT_BYTES: usize = 1024;
const MAX_EFFECTS: u64 = 64;
const PROFILE: &str = "lese.operations";
const GRANTS: [&str; 3] = ["suzaku.read", "suzaku.edit", "suzaku.language"];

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
    json!({"schema_version":1,"profile":PROFILE,"operations":[
        {"name":"suzaku.revision","parameters":{},"result":"integer","capability":"suzaku.read"},
        {"name":"suzaku.draft.read","parameters":{},"result":"string","capability":"suzaku.read"},
        {"name":"suzaku.draft.replace","parameters":{"text":"string","revision":"integer"},"result":"integer","capability":"suzaku.edit"},
        {"name":"suzaku.candidates.list","parameters":{},"result":"string_list","capability":"suzaku.read"},
        {"name":"suzaku.candidates.select","parameters":{"index":"integer","revision":"integer"},"result":"integer","capability":"suzaku.edit"},
        {"name":"suzaku.language.read","parameters":{},"result":"string","capability":"suzaku.read"},
        {"name":"suzaku.language.set","parameters":{"language":"string","revision":"integer"},"result":"integer","capability":"suzaku.language"}
    ]})
}

/// Run once against an explicitly chosen local worker, without a shell or retry.
/// Only a successful worker exit, EOF and a validated report publish the result.
/// On failure all local state is discarded; no external effects are registered.
pub fn run(worker: &Path, source: &str, options: RunOptions) -> Result<Value, String> {
    let deadline = Instant::now()
        .checked_add(options.timeout)
        .ok_or("invalid_timeout")?;
    if !(Duration::from_millis(100)..=Duration::from_secs(10)).contains(&options.timeout) {
        return Err("invalid_timeout".into());
    }
    if source.len() > MAX_SOURCE_BYTES || source.contains('\0') {
        return Err("invalid_source".into());
    }
    let mut host = LocalHost::new(&options)?;
    let mut random = [0_u8; 32];
    SystemRandom::new()
        .fill(&mut random)
        .map_err(|_| "scope_randomness_unavailable")?;
    let scope_id: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let scope = json!({"window":"suzaku_local","epoch":scope_id,"session":scope_id});
    let start = json!({
        "agent_worker_version":4,"kind":"start","profile":PROFILE,
        "scope":scope,"source":source,"arguments":{},
        "operations":catalog()["operations"],"grants":options.grants
    });
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or("worker_deadline")?;
    let mut worker = transport::Worker::spawn(worker, remaining)?;
    send(&mut worker, &start)?;
    let mut challenges = HashSet::new();
    loop {
        before_deadline(deadline)?;
        let frame = worker.receive()?.ok_or("missing_worker_report")?;
        let frame_value = strict_json::parse(&frame)?;
        match frame_value.get("kind").and_then(Value::as_str) {
            Some("request") => {
                if frame.len() > 64 * 1024 {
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
                validate_request(request, &scope, host.effects + 1)?;
                before_deadline(deadline)?;
                let operation_deadline = (Instant::now()
                    + Duration::from_millis(request["budget_ms"].as_u64().unwrap()))
                .min(deadline);
                let outcome = host.dispatch(request);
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
            }
            Some("report") => {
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
                validate_report(&report, host.effects)?;
                worker.finish()?;
                before_deadline(deadline)?;
                return host.report(report);
            }
            Some("error") => {
                exact(&frame_value, &["agent_worker_version", "kind", "error"])?;
                version(&frame_value)?;
                if frame_value["error"]
                    .as_str()
                    .is_none_or(|text| text.len() > 1024)
                {
                    return Err("invalid_worker_error".into());
                }
                // Compiler diagnostics may contain source or input. Never echo them.
                return Err("leselang_worker_rejected".into());
            }
            _ => return Err("unexpected_worker_frame".into()),
        }
    }
}

fn send(worker: &mut transport::Worker, value: &Value) -> Result<(), String> {
    let frame = serde_json::to_vec(value).map_err(|_| "frame_encoding_failed")?;
    worker.send(&frame)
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
    revision: u64,
    effects: u64,
    grants: HashSet<String>,
}

impl LocalHost {
    fn new(options: &RunOptions) -> Result<Self, String> {
        valid_draft(&options.draft)?;
        let language = BuiltinLanguage::resolve(&options.language).ok_or("unsupported_language")?;
        let mut grants = HashSet::new();
        for grant in &options.grants {
            if !GRANTS.contains(&grant.as_str()) || !grants.insert(grant.clone()) {
                return Err("invalid_grant".into());
            }
        }
        let mut engine = XRTabletImeEngine::new(EngineConfig {
            default_language: language.id().into(),
            ..EngineConfig::default()
        });
        engine.seed(&options.draft);
        Ok(Self {
            engine,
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
        let declaration = catalog()["operations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["name"] == operation)
            .cloned()
            .ok_or("unknown_operation")?;
        let capability = declaration["capability"]
            .as_str()
            .ok_or("invalid_catalog")?;
        if !self.grants.contains(capability) {
            return Err("capability_denied");
        }
        let arguments = &request["arguments"];
        let keys: Vec<_> = declaration["parameters"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        exact(arguments, &keys)?;
        let write = matches!(
            operation,
            "suzaku.draft.replace" | "suzaku.candidates.select" | "suzaku.language.set"
        );
        let next_revision = if write {
            if integer(&arguments["revision"])? != self.revision {
                return Err("stale_revision");
            }
            self.revision.checked_add(1).ok_or("revision_exhausted")?
        } else {
            self.revision
        };
        let result = match operation {
            "suzaku.revision" => json!(self.revision.to_string()),
            "suzaku.draft.read" => json!(self.engine.snapshot().draft_text),
            "suzaku.language.read" => json!(self.engine.snapshot().active_language),
            "suzaku.candidates.list" => self.candidates()?,
            "suzaku.draft.replace" => {
                let text = arguments["text"].as_str().ok_or("invalid_draft")?;
                valid_draft(text)?;
                self.engine.seed(text);
                json!(next_revision.to_string())
            }
            "suzaku.language.set" => {
                let language = arguments["language"]
                    .as_str()
                    .and_then(BuiltinLanguage::resolve)
                    .ok_or("unsupported_language")?;
                self.engine.set_language(language.id());
                json!(next_revision.to_string())
            }
            "suzaku.candidates.select" => {
                let index = usize::try_from(integer(&arguments["index"])?)
                    .map_err(|_| "invalid_candidate_index")?;
                if index >= self.engine.candidates().len() {
                    return Err("invalid_candidate_index");
                }
                self.engine.select_candidate(index);
                json!(next_revision.to_string())
            }
            _ => return Err("unknown_operation"),
        };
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
