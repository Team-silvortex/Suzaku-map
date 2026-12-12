//! Explicit installed-worker contract inspection, never execution authority.
//!
//! A worker's self-description is not origin verification or a sandbox. The
//! caller still chooses a trusted executable; no user input or grant is sent.
use std::{collections::HashSet, path::Path, time::Duration};

use serde_json::{Value, json};

use super::{
    MAX_EFFECTS, MAX_SOURCE_BYTES, MAX_TASK_ARGUMENT_BYTES, MAX_TASK_ARGUMENT_TOTAL_BYTES,
    MAX_TASK_ARGUMENTS, PROFILE, registry, strict_json, transport,
};

/// Inspect a trusted, explicitly chosen worker using its fixed discovery mode.
/// Older workers fail explicitly; this never falls back to execution, changes
/// the existing `run` contract, or grants/attaches a local or native target.
pub fn worker_check(path: &Path, timeout: Duration) -> Result<Value, String> {
    if !(Duration::from_millis(100)..=Duration::from_secs(10)).contains(&timeout) {
        return Err("invalid_timeout".into());
    }
    let mut worker = transport::Worker::spawn_discovery(path, timeout)?;
    let frame = worker.receive()?.ok_or("missing_worker_capabilities")?;
    let description = strict_json::parse(&frame)?;
    let summary = compatible_summary(&description)?;
    // A valid JSON prefix alone is not discovery success: require exactly one
    // LF-framed record, EOF on both pipes and actual successful process exit.
    worker.finish()?;
    Ok(summary)
}

fn compatible_summary(description: &Value) -> Result<Value, &'static str> {
    if description["schema_version"].as_u64() != Some(1)
        || description["kind"] != "scalar_worker_capabilities"
        || description["agent_worker_version"].as_u64() != Some(4)
    {
        return Err("unsupported_worker_capabilities");
    }
    let profiles = description["profiles"]
        .as_array()
        .ok_or("invalid_worker_capabilities")?;
    let mut seen = HashSet::new();
    for profile in profiles {
        let profile = profile.as_str().ok_or("invalid_worker_capabilities")?;
        if profile.is_empty() || !seen.insert(profile) {
            return Err("invalid_worker_capabilities");
        }
    }
    if !seen.contains(PROFILE)
        || !description["default_profile"]
            .as_str()
            .is_some_and(|profile| seen.contains(profile))
    {
        return Err("incompatible_worker_profile");
    }
    let entry = &description["entry"];
    if entry["name"] != "main"
        || entry["arguments"] != "named_strings"
        || entry["allow_nul"].as_bool() != Some(false)
    {
        return Err("incompatible_worker_entry");
    }
    minimum(entry, "max_arguments", MAX_TASK_ARGUMENTS as u64)?;
    minimum(entry, "max_argument_bytes", MAX_TASK_ARGUMENT_BYTES as u64)?;
    minimum(
        entry,
        "max_total_argument_bytes",
        MAX_TASK_ARGUMENT_TOTAL_BYTES as u64,
    )?;

    for (kind, encoding) in [
        ("integer", "canonical_u64_decimal_string"),
        ("boolean", "boolean"),
        ("string", "string"),
        ("none", "null"),
        ("optional_string", "string_or_null"),
        ("string_list", "string_array"),
    ] {
        if description["scalar_encodings"][kind] != encoding {
            return Err("incompatible_worker_scalar_encoding");
        }
    }

    let catalog = &description["catalog"];
    // Each target uses its own subset, not the combined coverage inventory.
    let local = target_capacity(catalog, registry::Target::Local)?;
    let native = target_capacity(catalog, registry::Target::Native)?;
    // A worker supporting only larger catalogs remains usable for the two
    // established draft targets. Report the optional preview separately.
    let settings = match target_capacity(catalog, registry::Target::Settings) {
        Ok(capacity) => capacity,
        Err(reason) => json!({"supported":false, "reason":reason}),
    };
    let limits = &description["limits"];
    for (name, required) in [
        ("max_source_bytes", MAX_SOURCE_BYTES as u64),
        ("max_scalar_string_bytes", 4096),
        ("max_string_list_items", 64),
        ("max_string_list_total_bytes", 4096),
        ("max_requests", MAX_EFFECTS),
        ("max_start_frame_bytes", 128 * 1024),
        ("max_exchange_frame_bytes", 64 * 1024),
        ("max_inner_message_bytes", 32 * 1024),
        ("max_report_json_bytes", 128 * 1024),
        ("max_terminal_frame_bytes", 512 * 1024),
    ] {
        minimum(limits, name, required)?;
    }
    // These are worker-selected defaults, not negotiable upper capacities.
    // Existing report and request admission intentionally keep their bounds.
    if limits["initial_fuel"].as_u64() != Some(10_000)
        || limits["exchange_timeout_ms"].as_u64() != Some(5000)
    {
        return Err("incompatible_worker_execution_defaults");
    }

    // Never echo arbitrary fields, profile names, paths or worker diagnostics.
    Ok(json!({
        "ok": true,
        "mode": "worker_capabilities_only",
        "schema_version": 1,
        "agent_worker_version": 4,
        "profile": PROFILE,
        "entry": {"name": "main", "arguments": "named_strings"},
        "targets": {"local": local, "native": native, "settings": settings},
        "host_max_requests": MAX_EFFECTS,
        "authorization_granted": false,
        "worker_origin_verified": false,
        "native_attached": false
    }))
}

fn minimum(value: &Value, field: &str, required: u64) -> Result<u64, &'static str> {
    value[field]
        .as_u64()
        .filter(|capacity| *capacity >= required)
        .ok_or("insufficient_worker_capacity")
}

fn target_capacity(catalog: &Value, target: registry::Target) -> Result<Value, &'static str> {
    let operations: Vec<_> = registry::OPERATIONS
        .iter()
        .filter(|operation| operation.available_for(target))
        .collect();
    let count = operations.len() as u64;
    if !catalog["min_operations"]
        .as_u64()
        .is_some_and(|minimum| minimum > 0 && minimum <= count)
    {
        return Err("insufficient_worker_catalog_capacity");
    }
    let capacity = minimum(catalog, "max_operations", count)?;
    // Task input identifiers are allowed up to 64 bytes by the public API.
    minimum(catalog, "max_identifier_bytes", 64)?;
    for operation in operations {
        minimum(
            catalog,
            "max_parameters_per_operation",
            operation.parameters.len() as u64,
        )?;
        minimum(
            catalog,
            "max_qualified_name_bytes",
            operation.name.len() as u64,
        )?;
        minimum(
            catalog,
            "max_qualified_name_bytes",
            operation.capability.as_str().len() as u64,
        )?;
    }
    Ok(json!({"operations": count, "worker_capacity": capacity, "remaining": capacity - count}))
}
