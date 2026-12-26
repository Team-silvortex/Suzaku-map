//! Opt-in scalar-v4 extensions. Discovery never receives task data and
//! measurements cannot validate an effect or turn a failed run into success.
use std::{path::Path, time::Instant};

use serde_json::Value;

use super::{
    Target, before_deadline, discovery, exact, strict_json,
    transport::{Mode, Worker},
    version,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompileDiagnostics {
    V1,
    V2,
}

/// Session options for one isolated run. The default sends an ordinary v4
/// start directly, including on older workers without discovery support.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WorkerOptions {
    pub compile_diagnostics: Option<CompileDiagnostics>,
    pub execution_profile: bool,
}

impl WorkerOptions {
    pub(super) fn open(
        self,
        path: &Path,
        target: Target,
        deadline: Instant,
        start: &mut Value,
    ) -> Result<Worker, String> {
        if self == Self::default() {
            return Worker::start(path, deadline, Mode::Serve);
        }

        let summary = discovery::inspect(path, deadline)?;
        if (target == Target::Settings && summary["targets"]["settings"]["supported"] == false)
            || (target == Target::Keyboard && summary["targets"]["keyboard"]["supported"] == false)
        {
            return Err("insufficient_worker_catalog_capacity".into());
        }
        let features = &summary["worker_features"];
        if let Some(version) = self.compile_diagnostics {
            let (key, wire) = match version {
                CompileDiagnostics::V1 => ("compile_diagnostics_v1", "v1"),
                CompileDiagnostics::V2 => ("compile_diagnostics_v2", "v2"),
            };
            if features[key] != true {
                return Err("unsupported_compile_diagnostics".into());
            }
            start["compile_diagnostics"] = Value::from(wire);
        }
        if !self.execution_profile {
            return Worker::start(path, deadline, Mode::Serve);
        }
        if features["execution_profile_v1"] != true {
            return Err("unsupported_execution_profile".into());
        }
        let mut worker = Worker::start(path, deadline, Mode::Profiled)?;
        let frame = worker.receive()?.ok_or("missing_profile_ready")?;
        let ready = strict_json::parse(&frame)?;
        exact(&ready, &["agent_worker_version", "kind", "profile_version"])?;
        version(&ready)?;
        if ready["kind"] != "profile_ready" || ready["profile_version"].as_u64() != Some(1) {
            return Err("invalid_profile_ready".into());
        }
        worker.ensure_idle()?;
        before_deadline(deadline)?;
        Ok(worker)
    }

    // Remove optional metadata only from a negotiated terminal envelope.
    // Missing or unusable counters give a null sample. Never leak unknown data.
    pub(super) fn take_profile(self, frame: &mut Value, effects: u64) -> Option<Value> {
        self.execution_profile.then(|| {
            frame
                .as_object_mut()
                .and_then(|map| map.remove("worker_profile"))
                .filter(|p| valid_sample(p, effects))
                .unwrap_or(Value::Null)
        })
    }

    pub(super) fn rejection(
        self,
        frame: &mut Value,
        source: &str,
        effects: u64,
    ) -> Result<&'static str, &'static str> {
        version(frame)?;
        self.take_profile(frame, effects);
        let diagnostic = frame
            .as_object_mut()
            .and_then(|map| map.remove("diagnostic"));
        exact(frame, &["agent_worker_version", "kind", "error"])?;
        if frame["error"].as_str().is_none_or(|text| text.len() > 1024) {
            return Err("invalid_worker_error");
        }
        let Some(detail) = diagnostic else {
            return Ok("leselang_worker_rejected");
        };
        let Some(level) = self.compile_diagnostics else {
            return Err("invalid_fields");
        };
        if effects != 0 || detail["phase"] != "compile" {
            return Err("invalid_compile_diagnostic");
        }
        // Both v1 editor cases include input-dependent fields. Validate the
        // UTF-8 byte range locally and return only a fixed reason code.
        match detail["code"].as_str() {
            Some("unknown_operation") => {
                exact(&detail, &["phase", "code", "operation", "span"])?;
                editor_location(&detail, source)?;
                Ok("leselang_unknown_operation")
            }
            Some("argument_type_mismatch") => {
                exact(
                    &detail,
                    &[
                        "phase",
                        "code",
                        "operation",
                        "parameter",
                        "expected",
                        "actual",
                        "span",
                    ],
                )?;
                editor_location(&detail, source)?;
                if detail["parameter"].as_str().is_none_or(str::is_empty)
                    || !scalar_name(&detail["expected"])
                    || !scalar_name(&detail["actual"])
                    || detail["expected"] == detail["actual"]
                {
                    return Err("invalid_compile_diagnostic");
                }
                Ok("leselang_argument_type_mismatch")
            }
            Some("syntax_call_depth_exceeded") if level == CompileDiagnostics::V2 => {
                exact(&detail, &["phase", "code"])?;
                Ok("leselang_syntax_call_depth_exceeded")
            }
            Some("control_source_rejected") if level == CompileDiagnostics::V2 => {
                exact(&detail, &["phase", "code", "reason"])?;
                match detail["reason"].as_str() {
                    Some("call_limit") => Ok("leselang_control_call_limit"),
                    Some("node_limit") => Ok("leselang_control_node_limit"),
                    Some("depth_limit") => Ok("leselang_control_depth_limit"),
                    _ => Err("invalid_compile_diagnostic"),
                }
            }
            _ => Err("invalid_compile_diagnostic"),
        }
    }
}

fn scalar_name(value: &Value) -> bool {
    matches!(
        value.as_str(),
        Some("integer" | "string" | "none" | "boolean" | "optional_string" | "string_list")
    )
}

fn editor_location(detail: &Value, source: &str) -> Result<(), &'static str> {
    let range = &detail["span"];
    exact(range, &["start", "end"])?;
    let offset = |field: &str| {
        range[field]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("invalid_compile_diagnostic")
    };
    let (start, end) = (offset("start")?, offset("end")?);
    if detail["operation"].as_str().is_none_or(str::is_empty)
        || start >= end
        || source.get(start..end).is_none()
    {
        return Err("invalid_compile_diagnostic");
    }
    Ok(())
}

fn valid_sample(sample: &Value, effects: u64) -> bool {
    exact(
        sample,
        &[
            "compile_ns",
            "vm_local_ns",
            "exchange_ns",
            "exchange_count",
            "effects_accepted",
        ],
    )
    .is_ok()
        && ["compile_ns", "vm_local_ns"]
            .iter()
            .all(|key| sample[key].is_null() || sample[key].is_u64())
        && sample["exchange_ns"].is_u64()
        && sample["exchange_count"].as_u64() == Some(effects)
        && sample["effects_accepted"].as_u64() == Some(effects)
}

#[cfg(test)]
mod tests {
    use super::*;
    use CompileDiagnostics::{V1, V2};
    use serde_json::json;

    fn code(level: CompileDiagnostics, diagnostic: Value) -> Result<&'static str, &'static str> {
        WorkerOptions {
            compile_diagnostics: Some(level),
            ..WorkerOptions::default()
        }
        .rejection(
            &mut json!({"agent_worker_version":4, "kind":"error",
                "error":"synthetic private marker", "diagnostic":diagnostic}),
            "中abc",
            0,
        )
    }

    #[test]
    fn diagnostic_ranges_are_exact_utf8_byte_spans_and_never_echo_source() {
        let mut detail = json!({"phase":"compile","code":"unknown_operation",
            "operation":"private.name","span":{"start":3,"end":6}});
        for level in [V1, V2] {
            assert_eq!(
                code(level, detail.clone()),
                Ok("leselang_unknown_operation")
            );
        }
        for (start, end) in [(0, 1), (1, 3), (3, 3), (5, 4), (3, 7), (0, u64::MAX)] {
            detail["span"] = json!({"start":start,"end":end});
            assert_eq!(code(V2, detail.clone()), Err("invalid_compile_diagnostic"));
        }
    }

    #[test]
    fn v2_reasons_require_the_selected_level_and_the_exact_documented_shape() {
        for (reason, expected) in [
            ("call_limit", "leselang_control_call_limit"),
            ("node_limit", "leselang_control_node_limit"),
            ("depth_limit", "leselang_control_depth_limit"),
        ] {
            let mut detail =
                json!({"phase":"compile","code":"control_source_rejected","reason":reason});
            assert_eq!(code(V2, detail.clone()), Ok(expected));
            assert_eq!(code(V1, detail.clone()), Err("invalid_compile_diagnostic"));
            detail["text"] = json!("private");
            assert_eq!(code(V2, detail), Err("invalid_fields"));
        }
        let syntax = json!({"phase":"compile","code":"syntax_call_depth_exceeded"});
        assert_eq!(code(V1, syntax.clone()), Err("invalid_compile_diagnostic"));
        assert_eq!(code(V2, syntax), Ok("leselang_syntax_call_depth_exceeded"));
    }
}
