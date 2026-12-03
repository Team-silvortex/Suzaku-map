//! Worker-facing error projection for the shared duplicate-key JSON parser.
pub(super) fn parse(raw: &[u8]) -> Result<serde_json::Value, String> {
    crate::strict_json::parse(raw).map_err(|_| "invalid_worker_json".into())
}
