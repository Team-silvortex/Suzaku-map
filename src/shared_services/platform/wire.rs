//! Strict, bounded Silvortex inference/v1 wire objects. No networking or identity
//! verification lives here. Builders do not authorize a request: the caller must
//! hold the current verified session and the independent task consent first.
//! Server diagnostic text is validated and discarded, never attached to errors.

use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use std::fmt;

pub const MAX_REQUEST_BYTES: usize = 16 * 1024;
pub const MAX_RESPONSE_BYTES: usize = 128 * 1024;
pub const CANDIDATES_PATH: &str = "/inference/v1/candidates";
pub const TRANSLATIONS_PATH: &str = "/inference/v1/translations";
pub const CAPABILITIES_PATH: &str = "/inference/v1/capabilities";
pub const PERMISSIONS_PATH: &str = "/inference/v1/permissions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "zh-Hans")]
    ChineseSimplified,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "ko")]
    Korean,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "pt")]
    Portuguese,
}

impl Language {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "en" => Some(Self::English),
            "zh-Hans" => Some(Self::ChineseSimplified),
            "ja" => Some(Self::Japanese),
            "ko" => Some(Self::Korean),
            "es" => Some(Self::Spanish),
            "fr" => Some(Self::French),
            "de" => Some(Self::German),
            "pt" => Some(Self::Portuguese),
            _ => None,
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::ChineseSimplified => "zh-Hans",
            Self::Japanese => "ja",
            Self::Korean => "ko",
            Self::Spanish => "es",
            Self::French => "fr",
            Self::German => "de",
            Self::Portuguese => "pt",
        }
    }

    pub const fn supports_candidates(self) -> bool {
        matches!(
            self,
            Self::English | Self::ChineseSimplified | Self::Japanese
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionState {
    NotStarted,
    PossiblyStarted,
    Finished,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageStatus {
    NotCharged,
    Unknown,
    Reported,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    AuthenticationRequired,
    SessionExpired,
    SessionRevoked,
    AccountDisabled,
    PermissionDenied,
    TaskNotEnabled,
    QuotaExhausted,
    DuplicateRequest,
    RequestConflict,
    RateLimited,
    DeadlineExceeded,
    ModelUnavailable,
    GatewayUnavailable,
    InvalidRequest,
    PayloadTooLarge,
    InvalidModelOutput,
}

pub type GatewayCode = ErrorCode;

impl ErrorCode {
    pub const fn accepts_status(self, status: u16) -> bool {
        match self {
            Self::AuthenticationRequired | Self::SessionExpired | Self::SessionRevoked => {
                status == 401
            }
            Self::AccountDisabled
            | Self::PermissionDenied
            | Self::TaskNotEnabled
            | Self::QuotaExhausted => status == 403,
            Self::DuplicateRequest | Self::RequestConflict => status == 409,
            Self::RateLimited => status == 429,
            Self::DeadlineExceeded => status == 504,
            Self::ModelUnavailable | Self::GatewayUnavailable => status == 503,
            Self::InvalidRequest => status == 400 || status == 405,
            Self::PayloadTooLarge => status == 413,
            Self::InvalidModelOutput => status == 502,
        }
    }
}

/// Sanitized metadata only. No server message, user text or credentials survive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatewayFailure {
    pub status: u16,
    pub code: ErrorCode,
    pub request_id: String,
    pub retry_after_ms: Option<u64>,
    pub execution_state: ExecutionState,
    pub usage_status: UsageStatus,
    pub usage: Option<Usage>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    InvalidRequest,
    RequestTooLarge,
    InvalidResponse,
    ResponseTooLarge,
    InvalidHeaders,
    MismatchedSession,
    IdentityMismatch,
    Gateway(GatewayFailure),
}

impl fmt::Display for WireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidRequest => "Invalid Silvortex task request",
            Self::RequestTooLarge => "Silvortex task request exceeds its byte limit",
            Self::InvalidResponse => "Invalid Silvortex gateway response",
            Self::ResponseTooLarge => "Silvortex gateway response exceeds its byte limit",
            Self::InvalidHeaders => "Invalid Silvortex gateway response headers",
            Self::MismatchedSession => "Silvortex response belongs to another session",
            Self::IdentityMismatch => "Silvortex permission identity does not match",
            Self::Gateway(_) => "Silvortex gateway rejected the task request",
        })
    }
}

impl std::error::Error for WireError {}

#[derive(Clone, Copy)]
pub struct ResponseHeaders<'a> {
    pub request_id: Option<&'a str>,
    pub cache_control: Option<&'a str>,
}

/// Exactly the contract's lowercase, hyphenated UUID grammar; no UUID version
/// restriction and no dependency on a particular identity implementation.
pub fn valid_uuid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
            }
        })
}

/// These strings are authorized draft data, not a prompt or arbitrary chat API.
/// Debug is intentionally absent so request bodies are not casually logged.
#[derive(Clone, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CandidatesRequest {
    pub session_epoch: String,
    pub client_opt_in: bool,
    pub draft: String,
    pub local_conversion: String,
    pub context: String,
    pub language: Language,
    pub max_candidates: usize,
    pub timeout_ms: u64,
}

impl CandidatesRequest {
    pub fn new(
        session_epoch: &str,
        draft: &str,
        local_conversion: &str,
        context: &str,
        language: Language,
        max_candidates: usize,
        timeout_ms: u64,
    ) -> Result<Self, WireError> {
        if !valid_uuid(session_epoch)
            || !language.supports_candidates()
            || !plain_text(draft, 256, true)
            || !plain_text(local_conversion, 416, false)
            || !plain_text(context, 160, false)
            || !(1..=6).contains(&max_candidates)
            || !(20..=5000).contains(&timeout_ms)
        {
            return Err(WireError::InvalidRequest);
        }
        let request = Self {
            session_epoch: session_epoch.into(),
            client_opt_in: true,
            draft: draft.into(),
            local_conversion: local_conversion.into(),
            context: context.into(),
            language,
            max_candidates,
            timeout_ms,
        };
        request.validate()?;
        Ok(request)
    }

    pub fn validate(&self) -> Result<(), WireError> {
        if !valid_uuid(&self.session_epoch)
            || !self.client_opt_in
            || !self.language.supports_candidates()
            || !plain_text(&self.draft, 256, true)
            || !plain_text(&self.local_conversion, 416, false)
            || !plain_text(&self.context, 160, false)
            || !(1..=6).contains(&self.max_candidates)
            || !(20..=5000).contains(&self.timeout_ms)
        {
            return Err(WireError::InvalidRequest);
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        encode(self)
    }
}

#[derive(Clone, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TranslationRequest {
    pub session_epoch: String,
    pub client_opt_in: bool,
    pub text: String,
    pub source_language: Language,
    pub target_language: Language,
    pub timeout_ms: u64,
}

impl TranslationRequest {
    pub fn new(
        session_epoch: &str,
        text: &str,
        source_language: Language,
        target_language: Language,
    ) -> Result<Self, WireError> {
        if !valid_uuid(session_epoch) || !plain_text(text, 1000, true) {
            return Err(WireError::InvalidRequest);
        }
        let request = Self {
            session_epoch: session_epoch.into(),
            client_opt_in: true,
            text: text.into(),
            source_language,
            target_language,
            timeout_ms: 30_000,
        };
        request.validate()?;
        Ok(request)
    }

    pub fn validate(&self) -> Result<(), WireError> {
        if !valid_uuid(&self.session_epoch)
            || !self.client_opt_in
            || !plain_text(&self.text, 1000, true)
            || self.timeout_ms != 30_000
        {
            return Err(WireError::InvalidRequest);
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        encode(self)
    }
}

fn encode<T: Serialize>(request: &T) -> Result<Vec<u8>, WireError> {
    let bytes = serde_json::to_vec(request).map_err(|_| WireError::InvalidRequest)?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(WireError::RequestTooLarge);
    }
    Ok(bytes)
}

fn plain_text(value: &str, maximum: usize, require_content: bool) -> bool {
    value.chars().count() <= maximum
        && (!require_content || !value.trim().is_empty())
        && !value
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\t'))
}

fn present_value<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// Used WITHOUT serde(default): a missing property is an error, while an
/// explicitly present JSON null is allowed. Even a transparent Option wrapper
/// would otherwise inherit Serde's missing-field-as-None behavior.
fn required_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateKind {
    Word,
    Sentence,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub text: String,
    pub kind: CandidateKind,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidatesResponse {
    pub request_id: String,
    pub session_epoch: String,
    pub execution_state: ExecutionState,
    pub usage_status: UsageStatus,
    pub model_id: String,
    #[serde(default, deserialize_with = "present_value")]
    pub usage: Option<Usage>,
    pub candidates: Vec<Candidate>,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TranslationResponse {
    pub request_id: String,
    pub session_epoch: String,
    pub execution_state: ExecutionState,
    pub usage_status: UsageStatus,
    pub model_id: String,
    #[serde(default, deserialize_with = "present_value")]
    pub usage: Option<Usage>,
    pub translation: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGatewayError {
    code: ErrorCode,
    message: String,
    request_id: String,
    #[serde(deserialize_with = "required_nullable")]
    retry_after_ms: Option<u64>,
    execution_state: ExecutionState,
    usage_status: UsageStatus,
    #[serde(default, deserialize_with = "present_value")]
    usage: Option<Usage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ErrorResponse {
    error: RawGatewayError,
    #[serde(default, deserialize_with = "present_value")]
    session_epoch: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    Disabled,
    Synthetic,
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnavailableReason {
    NotConfigured,
    PolicyUnconfirmed,
    AdministrativelyDisabled,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskCapability {
    pub enabled: bool,
    pub languages: Vec<Language>,
    #[serde(deserialize_with = "required_nullable")]
    pub unavailable_reason: Option<UnavailableReason>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tasks {
    pub candidates: TaskCapability,
    pub translations: TaskCapability,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelSource {
    Synthetic,
    Configured,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Task {
    Candidates,
    Translations,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelCapability {
    pub id: String,
    pub source: ModelSource,
    pub tasks: Vec<Task>,
    pub languages: Vec<Language>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub maximum_request_bytes: u64,
    pub maximum_response_bytes: u64,
    pub candidate_draft_scalars: u64,
    pub candidate_context_scalars: u64,
    pub candidate_local_conversion_scalars: u64,
    pub candidate_count: u64,
    pub candidate_new_text_scalars: u64,
    pub candidate_total_text_scalars: u64,
    pub candidate_default_timeout_ms: u64,
    pub candidate_minimum_timeout_ms: u64,
    pub candidate_maximum_timeout_ms: u64,
    pub translation_input_scalars: u64,
    pub translation_output_scalars: u64,
    pub translation_timeout_ms: u64,
}

impl Limits {
    pub const fn expected() -> Self {
        Self {
            maximum_request_bytes: 16_384,
            maximum_response_bytes: 131_072,
            candidate_draft_scalars: 256,
            candidate_context_scalars: 160,
            candidate_local_conversion_scalars: 416,
            candidate_count: 6,
            candidate_new_text_scalars: 160,
            candidate_total_text_scalars: 416,
            candidate_default_timeout_ms: 1200,
            candidate_minimum_timeout_ms: 20,
            candidate_maximum_timeout_ms: 5000,
            translation_input_scalars: 1000,
            translation_output_scalars: 2000,
            translation_timeout_ms: 30_000,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdempotencyPolicy {
    pub retention_seconds: u64,
    pub policy_status: String,
    pub response_replay: bool,
    pub scope: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    pub request_id: String,
    pub api_version: String,
    pub contract_status: String,
    pub execution_mode: ExecutionMode,
    pub upstream_calls_enabled: bool,
    pub tasks: Tasks,
    pub models: Vec<ModelCapability>,
    pub limits: Limits,
    pub idempotency: IdempotencyPolicy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionReason {
    PermissionNotGranted,
    GatewayDisabled,
    QuotaExhausted,
    Enabled,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskPermission {
    pub allowed: bool,
    pub reason: PermissionReason,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionTasks {
    pub candidates: TaskPermission,
    // Unlike Capabilities.tasks.translations, this key is singular.
    pub translation: TaskPermission,
}

/// Identity data deliberately has no Debug implementation.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Permissions {
    pub request_id: String,
    pub issuer: String,
    pub subject: String,
    pub session_expires_at: String,
    pub access_token_expires_at: String,
    pub permissions: PermissionTasks,
}

impl Permissions {
    /// Floor fractional seconds conservatively; the caller must still verify
    /// identity and convert this wall-clock bound into a monotonic lease.
    pub fn expires_unix_seconds(&self) -> Result<i64, WireError> {
        Ok(timestamp(&self.session_expires_at)?.min(timestamp(&self.access_token_expires_at)?))
    }
}

pub fn parse_capabilities(
    status: u16,
    headers: ResponseHeaders<'_>,
    body: &[u8],
) -> Result<Capabilities, WireError> {
    success_status(status, headers, body, None)?;
    let response: Capabilities = decode(body)?;
    correlation(headers, &response.request_id)?;
    if response.api_version != "silvortex.inference/v1"
        || response.contract_status != "proposal"
        || response.limits != Limits::expected()
        || response.idempotency.retention_seconds != 604_800
        || response.idempotency.policy_status != "proposal"
        || response.idempotency.response_replay
        || response.idempotency.scope != "issuer_subject_application_client"
    {
        return Err(WireError::InvalidResponse);
    }
    for task in [&response.tasks.candidates, &response.tasks.translations] {
        if !unique(&task.languages) || (task.enabled && task.unavailable_reason.is_some()) {
            return Err(WireError::InvalidResponse);
        }
    }
    let mode_consistent = match response.execution_mode {
        ExecutionMode::Disabled => {
            !response.upstream_calls_enabled
                && !response.tasks.candidates.enabled
                && !response.tasks.translations.enabled
        }
        ExecutionMode::Synthetic => !response.upstream_calls_enabled,
        ExecutionMode::Live => response.upstream_calls_enabled,
    };
    if !mode_consistent {
        return Err(WireError::InvalidResponse);
    }
    let mut model_ids = std::collections::HashSet::new();
    for model in &response.models {
        if !plain_text(&model.id, 128, true)
            || model.id.chars().any(char::is_control)
            || !model_ids.insert(&model.id)
            || model.tasks.is_empty()
            || model.languages.is_empty()
            || !unique(&model.tasks)
            || !unique(&model.languages)
            || (response.execution_mode == ExecutionMode::Synthetic
                && model.source != ModelSource::Synthetic)
            || (response.execution_mode == ExecutionMode::Live
                && model.source != ModelSource::Configured)
        {
            return Err(WireError::InvalidResponse);
        }
    }
    Ok(response)
}

pub fn parse_permissions(
    status: u16,
    headers: ResponseHeaders<'_>,
    body: &[u8],
    expected_issuer: &str,
    expected_subject: &str,
) -> Result<Permissions, WireError> {
    success_status(status, headers, body, None)?;
    let response: Permissions = decode(body)?;
    correlation(headers, &response.request_id)?;
    if !plain_text(&response.subject, 256, true)
        || response.subject.chars().any(char::is_control)
        || !valid_issuer(&response.issuer)
    {
        return Err(WireError::InvalidResponse);
    }
    response.expires_unix_seconds()?;
    if response.issuer != expected_issuer || response.subject != expected_subject {
        return Err(WireError::IdentityMismatch);
    }
    for task in [
        &response.permissions.candidates,
        &response.permissions.translation,
    ] {
        if task.allowed != (task.reason == PermissionReason::Enabled) {
            return Err(WireError::InvalidResponse);
        }
    }
    Ok(response)
}

pub fn parse_candidates(
    status: u16,
    headers: ResponseHeaders<'_>,
    body: &[u8],
    request: &CandidatesRequest,
) -> Result<CandidatesResponse, WireError> {
    request.validate()?;
    success_status(status, headers, body, Some(&request.session_epoch))?;
    let response: CandidatesResponse = decode(body)?;
    correlation(headers, &response.request_id)?;
    epoch(&response.session_epoch, &request.session_epoch)?;
    validate_success(
        response.execution_state,
        response.usage_status,
        &response.usage,
        &response.model_id,
    )?;
    if response.candidates.len() > request.max_candidates
        || response
            .candidates
            .iter()
            .any(|candidate| !valid_candidate(&candidate.text, request))
    {
        return Err(WireError::InvalidResponse);
    }
    Ok(response)
}

pub fn parse_translation(
    status: u16,
    headers: ResponseHeaders<'_>,
    body: &[u8],
    request: &TranslationRequest,
) -> Result<TranslationResponse, WireError> {
    request.validate()?;
    success_status(status, headers, body, Some(&request.session_epoch))?;
    let response: TranslationResponse = decode(body)?;
    correlation(headers, &response.request_id)?;
    epoch(&response.session_epoch, &request.session_epoch)?;
    validate_success(
        response.execution_state,
        response.usage_status,
        &response.usage,
        &response.model_id,
    )?;
    if !plain_text(&response.translation, 2000, true) {
        return Err(WireError::InvalidResponse);
    }
    Ok(response)
}

pub fn parse_error(
    status: u16,
    headers: ResponseHeaders<'_>,
    body: &[u8],
    captured_epoch: Option<&str>,
) -> Result<GatewayFailure, WireError> {
    if captured_epoch.is_some_and(|captured| !valid_uuid(captured)) {
        return Err(WireError::InvalidRequest);
    }
    let response: ErrorResponse = decode(body)?;
    correlation(headers, &response.error.request_id)?;
    if let Some(received) = response.session_epoch.as_deref() {
        if !valid_uuid(received) {
            return Err(WireError::InvalidResponse);
        }
        if let Some(captured) = captured_epoch {
            epoch(received, captured)?;
        }
    }
    let error = response.error;
    if !error.code.accepts_status(status)
        || !plain_text(&error.message, 256, true)
        || error.message.chars().any(char::is_control)
        || (error.usage_status == UsageStatus::Reported && error.usage.is_none())
    {
        return Err(WireError::InvalidResponse);
    }
    Ok(GatewayFailure {
        status,
        code: error.code,
        request_id: error.request_id,
        retry_after_ms: error.retry_after_ms,
        execution_state: error.execution_state,
        usage_status: error.usage_status,
        usage: error.usage,
    })
}

fn success_status(
    status: u16,
    headers: ResponseHeaders<'_>,
    body: &[u8],
    captured_epoch: Option<&str>,
) -> Result<(), WireError> {
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(WireError::ResponseTooLarge);
    }
    if status != 200 {
        return Err(WireError::Gateway(parse_error(
            status,
            headers,
            body,
            captured_epoch,
        )?));
    }
    Ok(())
}

fn decode<T: DeserializeOwned>(body: &[u8]) -> Result<T, WireError> {
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(WireError::ResponseTooLarge);
    }
    serde_json::from_slice(body).map_err(|_| WireError::InvalidResponse)
}

fn correlation(headers: ResponseHeaders<'_>, request_id: &str) -> Result<(), WireError> {
    if !valid_uuid(request_id)
        || headers.request_id != Some(request_id)
        || headers.cache_control != Some("no-store")
    {
        return Err(WireError::InvalidHeaders);
    }
    Ok(())
}

fn epoch(received: &str, captured: &str) -> Result<(), WireError> {
    if !valid_uuid(received) || !valid_uuid(captured) {
        return Err(WireError::InvalidResponse);
    }
    if received != captured {
        return Err(WireError::MismatchedSession);
    }
    Ok(())
}

fn validate_success(
    state: ExecutionState,
    usage_status: UsageStatus,
    usage: &Option<Usage>,
    model_id: &str,
) -> Result<(), WireError> {
    if state != ExecutionState::Finished
        || (usage_status == UsageStatus::Reported && usage.is_none())
        || !plain_text(model_id, 128, true)
        || model_id.chars().any(char::is_control)
    {
        return Err(WireError::InvalidResponse);
    }
    Ok(())
}

fn valid_candidate(text: &str, request: &CandidatesRequest) -> bool {
    if !plain_text(text, 416, true) || text == request.draft || text == request.local_conversion {
        return false;
    }
    if text.chars().count() <= 160 {
        return true;
    }
    let fits = |prefix: &str| {
        !prefix.is_empty()
            && prefix.chars().count() <= 256
            && text
                .strip_prefix(prefix)
                .is_some_and(|suffix| suffix.chars().count() <= 160)
    };
    fits(&request.draft)
        || (request.language != Language::English && fits(&request.local_conversion))
}

fn unique<T: PartialEq>(items: &[T]) -> bool {
    items
        .iter()
        .enumerate()
        .all(|(index, item)| !items[..index].contains(item))
}

fn valid_issuer(value: &str) -> bool {
    !value
        .chars()
        .any(|ch| ch.is_control() || ch.is_whitespace())
        && reqwest::Url::parse(value).is_ok_and(|url| {
            url.scheme() == "https"
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none()
        })
}

/// RFC3339 calendar validation and a conservative whole-second expiry. Fractional
/// seconds are floored. A leap-second timestamp is refused rather than guessed.
fn timestamp(value: &str) -> Result<i64, WireError> {
    let invalid = || WireError::InvalidResponse;
    if !value.is_ascii() || !(20..=64).contains(&value.len()) {
        return Err(invalid());
    }
    let bytes = value.as_bytes();
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return Err(invalid());
    }
    let decimal = |start: usize, end: usize| -> Result<i64, WireError> {
        let part = &value[start..end];
        if !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(invalid());
        }
        part.parse().map_err(|_| invalid())
    };
    let year = decimal(0, 4)?;
    let month = decimal(5, 7)?;
    let day = decimal(8, 10)?;
    let hour = decimal(11, 13)?;
    let minute = decimal(14, 16)?;
    let second = decimal(17, 19)?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(invalid()),
    };
    if year == 0 || !(1..=days_in_month).contains(&day) || hour > 23 || minute > 59 || second > 59 {
        return Err(invalid());
    }
    let mut zone = 19;
    if bytes[zone] == b'.' {
        zone += 1;
        let start = zone;
        while zone < bytes.len() && bytes[zone].is_ascii_digit() {
            zone += 1;
        }
        if zone == start {
            return Err(invalid());
        }
    }
    let offset = match bytes.get(zone).copied() {
        Some(b'Z' | b'z') if zone + 1 == bytes.len() => 0,
        Some(sign @ (b'+' | b'-')) if zone + 6 == bytes.len() && bytes[zone + 3] == b':' => {
            let hours = decimal(zone + 1, zone + 3)?;
            let minutes = decimal(zone + 4, zone + 6)?;
            if hours > 23 || minutes > 59 {
                return Err(invalid());
            }
            let seconds = hours * 3600 + minutes * 60;
            if sign == b'+' { seconds } else { -seconds }
        }
        _ => return Err(invalid()),
    };
    let adjusted_year = year - i64::from(month <= 2);
    let era = adjusted_year / 400;
    let year_in_era = adjusted_year - era * 400;
    let adjusted_month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + day - 1;
    let day_of_era = year_in_era * 365 + year_in_era / 4 - year_in_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Ok(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const EPOCH: &str = "11111111-1111-4111-8111-111111111111";
    const REQUEST_ID: &str = "22222222-2222-4222-8222-222222222222";

    fn headers() -> ResponseHeaders<'static> {
        ResponseHeaders {
            request_id: Some(REQUEST_ID),
            cache_control: Some("no-store"),
        }
    }

    fn request() -> CandidatesRequest {
        CandidatesRequest::new(EPOCH, "Hello", "", "", Language::English, 2, 1200).unwrap()
    }

    fn candidates() -> Value {
        json!({"request_id":REQUEST_ID,"session_epoch":EPOCH,"execution_state":"finished",
            "usage_status":"not_charged","model_id":"synthetic-candidates-v1",
            "candidates":[{"text":"Hello world","kind":"sentence"},{"text":"Hello there","kind":"sentence"}]})
    }

    fn encoded(value: &Value) -> Vec<u8> {
        serde_json::to_vec(value).unwrap()
    }

    fn capabilities() -> Value {
        let limits: Value = serde_json::from_str(
            r#"{
            "maximum_request_bytes":16384,"maximum_response_bytes":131072,
            "candidate_draft_scalars":256,"candidate_context_scalars":160,
            "candidate_local_conversion_scalars":416,"candidate_count":6,
            "candidate_new_text_scalars":160,"candidate_total_text_scalars":416,
            "candidate_default_timeout_ms":1200,"candidate_minimum_timeout_ms":20,
            "candidate_maximum_timeout_ms":5000,"translation_input_scalars":1000,
            "translation_output_scalars":2000,"translation_timeout_ms":30000}"#,
        )
        .unwrap();
        json!({"request_id":REQUEST_ID,"api_version":"silvortex.inference/v1","contract_status":"proposal",
            "execution_mode":"disabled","upstream_calls_enabled":false,"models":[],"limits":limits,
            "tasks":{"candidates":{"enabled":false,"languages":["en","zh-Hans","ja"],"unavailable_reason":"not_configured"},
                "translations":{"enabled":false,"languages":["en","zh-Hans","ja","ko","es","fr","de","pt"],"unavailable_reason":"not_configured"}},
            "idempotency":{"retention_seconds":604800,"policy_status":"proposal","response_replay":false,"scope":"issuer_subject_application_client"}})
    }

    fn permissions() -> Value {
        json!({"request_id":REQUEST_ID,"issuer":"https://identity.example.invalid","subject":"synthetic-user-001",
            "session_expires_at":"2030-01-01T00:15:00Z","access_token_expires_at":"2030-01-01T00:10:00Z",
            "permissions":{"candidates":{"allowed":true,"reason":"enabled"},
                "translation":{"allowed":false,"reason":"permission_not_granted"}}})
    }

    #[test]
    fn canonical_uuid_grammar_does_not_assume_a_particular_uuid_version() {
        assert!(valid_uuid(EPOCH));
        assert!(valid_uuid("aaaaaaaa-bbbb-0000-ffff-cccccccccccc"));
        for invalid in [
            "",
            "11111111111141118111111111111111",
            "AAAAAAAA-bbbb-0000-ffff-cccccccccccc",
            "11111111-1111-4111-8111-11111111111g",
        ] {
            assert!(!valid_uuid(invalid));
        }
    }

    #[test]
    fn request_serialization_is_exact_and_preserves_authorized_unicode_and_whitespace() {
        let request = CandidatesRequest::new(
            EPOCH,
            "  你好",
            "你好",
            "😀\n\t",
            Language::ChineseSimplified,
            6,
            20,
        )
        .unwrap();
        let body: Value = serde_json::from_slice(&request.encode().unwrap()).unwrap();
        assert_eq!(
            body,
            json!({"session_epoch":EPOCH,"client_opt_in":true,"draft":"  你好","local_conversion":"你好",
            "context":"😀\n\t","language":"zh-Hans","max_candidates":6,"timeout_ms":20})
        );
        let translation =
            TranslationRequest::new(EPOCH, "Hello?", Language::English, Language::Japanese)
                .unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&translation.encode().unwrap()).unwrap(),
            json!({"session_epoch":EPOCH,"client_opt_in":true,"text":"Hello?","source_language":"en","target_language":"ja","timeout_ms":30000})
        );
    }

    #[test]
    fn request_builders_reject_language_controls_budget_and_missing_consent() {
        for (language, count, timeout) in [
            (Language::Korean, 2, 1200),
            (Language::English, 0, 1200),
            (Language::English, 7, 1200),
            (Language::English, 2, 19),
            (Language::English, 2, 5001),
        ] {
            assert!(
                CandidatesRequest::new(EPOCH, "hello", "", "", language, count, timeout).is_err()
            );
        }
        for text in [
            "".into(),
            "  ".into(),
            "x\r".into(),
            "x\0".into(),
            "😀".repeat(257),
        ] {
            assert!(
                CandidatesRequest::new(EPOCH, &text, "", "", Language::English, 1, 20).is_err()
            );
        }
        assert!(
            TranslationRequest::new(
                EPOCH,
                &"😀".repeat(1000),
                Language::English,
                Language::Japanese
            )
            .is_ok()
        );
        assert!(
            TranslationRequest::new(
                EPOCH,
                &"😀".repeat(1001),
                Language::English,
                Language::Japanese
            )
            .is_err()
        );
        let mut request = request();
        request.client_opt_in = false;
        assert!(matches!(request.encode(), Err(WireError::InvalidRequest)));
        assert!(matches!(
            encode(&"x".repeat(MAX_REQUEST_BYTES)),
            Err(WireError::RequestTooLarge)
        ));
    }

    #[test]
    fn generated_example_candidates_and_empty_results_are_valid_wire_results() {
        let response =
            parse_candidates(200, headers(), &encoded(&candidates()), &request()).unwrap();
        assert_eq!(response.candidates.len(), 2);
        assert_eq!(response.candidates[0].text, "Hello world");
        let mut empty = candidates();
        empty["candidates"] = json!([]);
        assert!(
            parse_candidates(200, headers(), &encoded(&empty), &request())
                .unwrap()
                .candidates
                .is_empty()
        );
    }

    #[test]
    fn required_headers_and_captured_epoch_are_checked_before_publication() {
        for bad in [
            ResponseHeaders {
                request_id: None,
                cache_control: Some("no-store"),
            },
            ResponseHeaders {
                request_id: Some(EPOCH),
                cache_control: Some("no-store"),
            },
            ResponseHeaders {
                request_id: Some(REQUEST_ID),
                cache_control: Some("public"),
            },
        ] {
            assert!(matches!(
                parse_candidates(200, bad, &encoded(&candidates()), &request()),
                Err(WireError::InvalidHeaders)
            ));
        }
        let mut value = candidates();
        value["session_epoch"] = json!(REQUEST_ID);
        assert!(matches!(
            parse_candidates(200, headers(), &encoded(&value), &request()),
            Err(WireError::MismatchedSession)
        ));
        assert!(matches!(
            parse_candidates(
                200,
                headers(),
                &vec![b' '; MAX_RESPONSE_BYTES + 1],
                &request()
            ),
            Err(WireError::ResponseTooLarge)
        ));
    }

    #[test]
    fn typed_parsing_rejects_duplicates_extra_fields_nulls_and_surrogates() {
        let body = String::from_utf8(encoded(&candidates())).unwrap();
        let duplicate = body.replacen("{", &format!("{{\"request_id\":\"{REQUEST_ID}\","), 1);
        assert!(parse_candidates(200, headers(), duplicate.as_bytes(), &request()).is_err());
        let nested = body.replace(
            "\"kind\":\"sentence\"",
            "\"kind\":\"sentence\",\"kind\":\"word\"",
        );
        assert!(parse_candidates(200, headers(), nested.as_bytes(), &request()).is_err());
        for pointer in ["/extra", "/candidates/0/tool", "/usage"] {
            let mut value = candidates();
            if pointer == "/candidates/0/tool" {
                value["candidates"][0]["tool"] = json!(true);
            } else {
                value[pointer.trim_start_matches('/')] = Value::Null;
            }
            assert!(parse_candidates(200, headers(), &encoded(&value), &request()).is_err());
        }
        let surrogate = body.replace("Hello world", "\\ud800");
        assert!(parse_candidates(200, headers(), surrogate.as_bytes(), &request()).is_err());
    }

    #[test]
    fn candidate_prefix_exemptions_are_exact_language_scoped_and_not_normalized() {
        let long = format!(" {}", "x".repeat(200));
        let request =
            CandidatesRequest::new(EPOCH, &long, "中文", "", Language::English, 2, 1200).unwrap();
        let mut value = candidates();
        value["candidates"] = json!([{"text":format!("{long} done"),"kind":"sentence"}]);
        assert!(parse_candidates(200, headers(), &encoded(&value), &request).is_ok());
        value["candidates"][0]["text"] = json!(format!("{} done", long.trim_start()));
        assert!(parse_candidates(200, headers(), &encoded(&value), &request).is_err());
        value["candidates"][0]["text"] = json!(format!("中文{}", "文".repeat(159)));
        assert!(parse_candidates(200, headers(), &encoded(&value), &request).is_err());
        let mut chinese = request.clone();
        chinese.language = Language::ChineseSimplified;
        assert!(parse_candidates(200, headers(), &encoded(&value), &chinese).is_ok());
        chinese.local_conversion = "文".repeat(257);
        value["candidates"][0]["text"] = json!(format!("{}!", chinese.local_conversion));
        assert!(parse_candidates(200, headers(), &encoded(&value), &chinese).is_err());
    }

    #[test]
    fn candidate_controls_echoes_counts_and_suffix_limits_are_enforced() {
        let mut value = candidates();
        for text in [
            "Hello".into(),
            " ".into(),
            "Hello\rworld".into(),
            "other".repeat(33),
            format!("Hello{}", "x".repeat(161)),
        ] {
            value["candidates"] = json!([{"text":text,"kind":"sentence"}]);
            assert!(parse_candidates(200, headers(), &encoded(&value), &request()).is_err());
        }
        value["candidates"] = json!([{"text":"Hello\nworld\t!","kind":"sentence"}]);
        assert!(parse_candidates(200, headers(), &encoded(&value), &request()).is_ok());
        value["candidates"] = json!([
            {"text":"Hello world","kind":"sentence"},
            {"text":"Hello world","kind":"sentence"},
            {"text":"Hello world","kind":"sentence"}
        ]);
        assert!(parse_candidates(200, headers(), &encoded(&value), &request()).is_err());
    }

    #[test]
    fn usage_metadata_requires_reported_counts_without_inventing_prices() {
        let mut value = candidates();
        value["usage_status"] = json!("reported");
        assert!(parse_candidates(200, headers(), &encoded(&value), &request()).is_err());
        value["usage"] = json!({"input_tokens":12,"output_tokens":3});
        let response = parse_candidates(200, headers(), &encoded(&value), &request()).unwrap();
        assert_eq!(response.usage.unwrap().output_tokens, 3);
        for usage in [
            json!({"input_tokens":-1,"output_tokens":3}),
            json!({"input_tokens":1.0,"output_tokens":3}),
            json!({"input_tokens":1,"output_tokens":3,"cost":0}),
        ] {
            value["usage"] = usage;
            assert!(parse_candidates(200, headers(), &encoded(&value), &request()).is_err());
        }
    }

    #[test]
    fn all_sixteen_error_codes_preserve_status_and_unknown_execution_accounting() {
        for (status, code) in [
            (401, "authentication_required"),
            (401, "session_expired"),
            (401, "session_revoked"),
            (403, "account_disabled"),
            (403, "permission_denied"),
            (403, "task_not_enabled"),
            (403, "quota_exhausted"),
            (409, "duplicate_request"),
            (409, "request_conflict"),
            (429, "rate_limited"),
            (504, "deadline_exceeded"),
            (503, "model_unavailable"),
            (503, "gateway_unavailable"),
            (400, "invalid_request"),
            (405, "invalid_request"),
            (413, "payload_too_large"),
            (502, "invalid_model_output"),
        ] {
            let value = json!({"error":{"code":code,"message":"synthetic diagnostic","request_id":REQUEST_ID,
                "retry_after_ms":null,"execution_state":"possibly_started","usage_status":"unknown"},"session_epoch":EPOCH});
            let error = parse_error(status, headers(), &encoded(&value), Some(EPOCH)).unwrap();
            assert_eq!(error.status, status);
            assert_eq!(error.usage_status, UsageStatus::Unknown);
            assert_eq!(error.execution_state, ExecutionState::PossiblyStarted);
            assert!(matches!(
                parse_candidates(status, headers(), &encoded(&value), &request()),
                Err(WireError::Gateway(_))
            ));
            assert!(parse_error(418, headers(), &encoded(&value), Some(EPOCH)).is_err());
        }
    }

    #[test]
    fn errors_accept_missing_epoch_but_reject_wrong_epoch_and_missing_nullable_fields() {
        let mut value = json!({"error":{"code":"rate_limited","message":"private synthetic message","request_id":REQUEST_ID,
            "retry_after_ms":1000,"execution_state":"not_started","usage_status":"not_charged"}});
        let failure = parse_error(429, headers(), &encoded(&value), Some(EPOCH)).unwrap();
        assert_eq!(failure.retry_after_ms, Some(1000));
        assert!(
            !format!("{} {failure:?}", WireError::Gateway(failure.clone()))
                .contains("private synthetic message")
        );
        value["session_epoch"] = json!(REQUEST_ID);
        assert!(matches!(
            parse_error(429, headers(), &encoded(&value), Some(EPOCH)),
            Err(WireError::MismatchedSession)
        ));
        value.as_object_mut().unwrap().remove("session_epoch");
        value["error"]
            .as_object_mut()
            .unwrap()
            .remove("retry_after_ms");
        assert!(parse_error(429, headers(), &encoded(&value), Some(EPOCH)).is_err());
    }

    #[test]
    fn disabled_capabilities_examples_are_complete_and_do_not_grant_any_task() {
        let response = parse_capabilities(200, headers(), &encoded(&capabilities())).unwrap();
        assert_eq!(response.execution_mode, ExecutionMode::Disabled);
        assert!(!response.upstream_calls_enabled);
        assert!(!response.tasks.candidates.enabled);
        let mut subset = capabilities();
        subset.as_object_mut().unwrap().remove("limits");
        subset["verified_subset"] = json!(true);
        assert!(parse_capabilities(200, headers(), &encoded(&subset)).is_err());
    }

    #[test]
    fn capabilities_reject_missing_nullable_fields_duplicates_unknowns_and_policy_expansion() {
        for edit in 0..7 {
            let mut value = capabilities();
            match edit {
                0 => {
                    value["tasks"]["candidates"]
                        .as_object_mut()
                        .unwrap()
                        .remove("unavailable_reason");
                }
                1 => value["tasks"]["candidates"]["languages"] = json!(["en", "en"]),
                2 => value["limits"]["candidate_count"] = json!(7),
                3 => value["idempotency"]["response_replay"] = json!(true),
                4 => value["tasks"]["candidates"]["enabled"] = json!(true),
                5 => value["tasks"]["extra"] = json!({}),
                _ => value["upstream_calls_enabled"] = json!(true),
            }
            assert!(parse_capabilities(200, headers(), &encoded(&value)).is_err());
        }
    }

    #[test]
    fn permission_identity_expiry_and_singular_translation_key_are_preserved() {
        let value = permissions();
        let response = parse_permissions(
            200,
            headers(),
            &encoded(&value),
            "https://identity.example.invalid",
            "synthetic-user-001",
        )
        .unwrap();
        assert!(response.permissions.candidates.allowed);
        assert!(!response.permissions.translation.allowed);
        assert_eq!(response.expires_unix_seconds().unwrap(), 1_893_456_600);
        assert!(matches!(
            parse_permissions(
                200,
                headers(),
                &encoded(&value),
                "https://identity.example.invalid",
                "other"
            ),
            Err(WireError::IdentityMismatch)
        ));
        let mut wrong_key = value.clone();
        let translation = wrong_key["permissions"]
            .as_object_mut()
            .unwrap()
            .remove("translation")
            .unwrap();
        wrong_key["permissions"]["translations"] = translation;
        assert!(
            parse_permissions(
                200,
                headers(),
                &encoded(&wrong_key),
                "https://identity.example.invalid",
                "synthetic-user-001"
            )
            .is_err()
        );
        let mut contradiction = value;
        contradiction["permissions"]["translation"]["allowed"] = json!(true);
        assert!(
            parse_permissions(
                200,
                headers(),
                &encoded(&contradiction),
                "https://identity.example.invalid",
                "synthetic-user-001"
            )
            .is_err()
        );
    }

    #[test]
    fn timestamps_check_real_calendar_offsets_and_floor_fractional_seconds() {
        assert_eq!(timestamp("1970-01-01T00:00:00Z").unwrap(), 0);
        assert_eq!(
            timestamp("2030-01-01T00:10:00.999Z").unwrap(),
            1_893_456_600
        );
        assert_eq!(
            timestamp("2030-01-01T01:10:00+01:00").unwrap(),
            1_893_456_600
        );
        for invalid in [
            "2030-02-29T00:00:00Z",
            "2030-00-01T00:00:00Z",
            "2030-01-00T00:00:00Z",
            "2030-01-01T24:00:00Z",
            "2030-01-01T00:00:60Z",
            "2030-01-01T00:00:00.Z",
            "2030-01-01T00:00:00+24:00",
        ] {
            assert!(timestamp(invalid).is_err());
        }
        assert!(timestamp("2028-02-29T00:00:00Z").is_ok());
    }

    #[test]
    fn translation_examples_check_output_epoch_and_scalar_not_byte_limits() {
        let request =
            TranslationRequest::new(EPOCH, "Hello", Language::English, Language::Japanese).unwrap();
        let mut value = json!({"request_id":REQUEST_ID,"session_epoch":EPOCH,"execution_state":"finished",
            "usage_status":"not_charged","model_id":"synthetic-translations-v1","translation":"こんにちは"});
        assert_eq!(
            parse_translation(200, headers(), &encoded(&value), &request)
                .unwrap()
                .translation,
            "こんにちは"
        );
        value["translation"] = json!("😀".repeat(2000));
        assert!(parse_translation(200, headers(), &encoded(&value), &request).is_ok());
        for invalid in ["😀".repeat(2001), "\r".into(), "  ".into()] {
            value["translation"] = json!(invalid);
            assert!(parse_translation(200, headers(), &encoded(&value), &request).is_err());
        }
    }
}
