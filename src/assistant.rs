//! Provider-neutral assistant tasks, independent of input prediction.
//!
//! A response is untrusted conversation text and at most one operation proposal,
//! never a grant, target binding, execution receipt or native edit. The task
//! contract opens no files or sockets; injected providers may perform I/O, and
//! the separate configuration store provides explicit bounded file operations. Owners
//! run tasks on a separate background worker, not on the
//! UI/IBus thread, and explicitly accept their completion into this RAM session.

mod config;
mod storage;
mod worker;
pub use config::{AssistantConfig, AssistantPolicy};
pub use storage::{AssistantConfigStore, AssistantStorageError};
pub use worker::{AssistantProviderFactory, AssistantRuntime};

use crate::leselang::registry::{self, Capability, Target};
use crate::model::{ModelConnection, ModelScope};
use crate::prediction::PredictionCancellation;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_MESSAGES: usize = 16;
pub const MAX_MESSAGE_BYTES: usize = 4096;
pub const MAX_MESSAGE_CHARS: usize = 1024;
pub const MAX_CONTEXT_BYTES: usize = 16 * 1024;
pub const MAX_REPLY_BYTES: usize = 8192;
pub const MAX_REPLY_CHARS: usize = 2000;
pub const MAX_RESPONSE_BYTES: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistantError {
    InvalidConfiguration,
    Disabled,
    CloudConsentRequired,
    Busy,
    InvalidRequest,
    InvalidResponse,
    InvalidProposal,
    Cancelled,
    Timeout,
    StaleResult,
    ProviderUnavailable,
    ProviderMismatch,
    ModelRequired,
    CredentialsMissing,
    AccessDenied,
    RateLimited,
    QuotaExceeded,
    SequenceExhausted,
}

impl std::fmt::Display for AssistantError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidConfiguration => "Invalid assistant configuration",
            Self::Disabled => "Assistant model is disabled",
            Self::CloudConsentRequired => "Separate assistant cloud consent is required",
            Self::Busy => "An assistant task is pending",
            Self::InvalidRequest => "Invalid or oversized assistant request",
            Self::InvalidResponse => "Invalid or oversized assistant response",
            Self::InvalidProposal => "Invalid assistant operation proposal",
            Self::Cancelled => "Assistant task cancelled; execution or billing is not determined",
            Self::Timeout => "Assistant task timed out; execution or billing is not determined",
            Self::StaleResult => "Assistant result no longer belongs to this session",
            Self::ProviderUnavailable => "Assistant provider is unavailable",
            Self::ProviderMismatch => "Assistant provider does not match the selected connection",
            Self::ModelRequired => "Select an explicit assistant model",
            Self::CredentialsMissing => {
                "Assistant credential environment variable is missing or invalid"
            }
            Self::AccessDenied => "Assistant service denied access",
            Self::RateLimited => "Assistant service rate limit reached",
            Self::QuotaExceeded => "Assistant service quota exhausted",
            Self::SequenceExhausted => "Assistant request sequence is exhausted",
        })
    }
}

impl std::error::Error for AssistantError {}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssistantRole {
    User,
    Assistant,
}

// Deliberately no Debug: conversation text does not belong in diagnostics.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssistantMessage {
    pub role: AssistantRole,
    pub text: String,
}

#[derive(Clone)]
pub struct AssistantRequest {
    pub version: u32,
    /// Assigned by the host and echoed by its adapter, not by the language model.
    pub request_id: u64,
    pub messages: Vec<AssistantMessage>,
    pub policy: AssistantPolicy,
}

fn bounded_text(text: &str, bytes: usize, chars: usize) -> bool {
    text.len() <= bytes
        && text.chars().count() <= chars
        && !text.trim().is_empty()
        && !text
            .chars()
            .any(|ch| ch.is_control() && ch != '\n' && ch != '\t')
}

impl AssistantRequest {
    pub fn validate(&self) -> Result<(), AssistantError> {
        self.policy
            .validate()
            .map_err(|_| AssistantError::InvalidRequest)?;
        if self.version != PROTOCOL_VERSION
            || self.request_id == 0
            || self.messages.is_empty()
            || self.messages.len() > MAX_MESSAGES
            || self.messages.len() % 2 != 1
            || self.messages.iter().enumerate().any(|(index, message)| {
                message.role
                    != if index % 2 == 0 {
                        AssistantRole::User
                    } else {
                        AssistantRole::Assistant
                    }
                    || !match message.role {
                        AssistantRole::User => {
                            bounded_text(&message.text, MAX_MESSAGE_BYTES, MAX_MESSAGE_CHARS)
                        }
                        AssistantRole::Assistant => {
                            bounded_text(&message.text, MAX_REPLY_BYTES, MAX_REPLY_CHARS)
                        }
                    }
            })
            || self
                .messages
                .iter()
                .map(|message| message.text.len())
                .sum::<usize>()
                > MAX_CONTEXT_BYTES
        {
            return Err(AssistantError::InvalidRequest);
        }
        Ok(())
    }
}

/// Model data only. No revision, target, capability or authority field exists.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssistantProposal {
    pub operation: String,
    pub arguments: Value,
}

impl AssistantProposal {
    pub fn validate(&self) -> Result<(), AssistantError> {
        let invalid = AssistantError::InvalidProposal;
        let spec = registry::find(&self.operation).ok_or(invalid)?;
        if !spec.available_for(Target::Native)
            || !matches!(spec.capability, Capability::Read | Capability::Edit)
        {
            return Err(invalid);
        }
        let arguments = self.arguments.as_object().ok_or(invalid)?;
        let parameters: Vec<_> = spec
            .parameters
            .iter()
            .filter(|(name, _)| *name != "revision")
            .collect();
        if arguments.len() != parameters.len() {
            return Err(invalid);
        }
        for (name, kind) in parameters {
            let value = arguments.get(*name).ok_or(invalid)?;
            match *kind {
                "integer"
                    if value.as_str().is_some_and(|text| {
                        text.parse::<u64>()
                            .is_ok_and(|number| number.to_string() == text)
                    }) => {}
                "string"
                    if value.as_str().is_some_and(|text| {
                        text.len() <= crate::leselang::MAX_DRAFT_BYTES
                            && text.chars().count() <= 256
                            && !text.chars().any(char::is_control)
                    }) => {}
                _ => return Err(invalid),
            }
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssistantResponse {
    pub version: u32,
    pub request_id: u64,
    pub message: String,
    pub proposal: Option<AssistantProposal>,
}

impl AssistantResponse {
    /// Bounded, duplicate-rejecting parse, not a provider-specific wire format.
    pub fn from_json(raw: &[u8]) -> Result<Self, AssistantError> {
        if raw.len() > MAX_RESPONSE_BYTES {
            return Err(AssistantError::InvalidResponse);
        }
        let value = crate::strict_json::parse(raw).map_err(|_| AssistantError::InvalidResponse)?;
        serde_json::from_value(value).map_err(|_| AssistantError::InvalidResponse)
    }

    pub fn validate_for(&self, request: &AssistantRequest) -> Result<(), AssistantError> {
        request.validate()?;
        if self.version != PROTOCOL_VERSION
            || self.request_id != request.request_id
            || !bounded_text(&self.message, MAX_REPLY_BYTES, MAX_REPLY_CHARS)
        {
            return Err(AssistantError::InvalidResponse);
        }
        if let Some(proposal) = &self.proposal {
            proposal.validate()?;
        }
        Ok(())
    }
}

struct Lease {
    cancelled: PredictionCancellation,
    deadline: Instant,
}

#[derive(Clone)]
pub struct AssistantCancellation(Arc<Lease>);

impl AssistantCancellation {
    pub fn cancel(&self) {
        self.0.cancelled.cancel();
    }
    pub fn check(&self) -> Result<(), AssistantError> {
        if self.0.cancelled.is_cancelled() {
            return Err(AssistantError::Cancelled);
        }
        if Instant::now() >= self.0.deadline {
            return Err(AssistantError::Timeout);
        }
        Ok(())
    }

    pub(crate) fn prediction_cancellation(&self) -> &PredictionCancellation {
        &self.0.cancelled
    }

    pub(crate) fn remaining(&self) -> Result<Duration, AssistantError> {
        self.check()?;
        self.0
            .deadline
            .checked_duration_since(Instant::now())
            .filter(|remaining| !remaining.is_zero())
            .ok_or(AssistantError::Timeout)
    }
}

/// An adapter owns deployment and credentials, never input prediction state.
pub trait AssistantProvider: Send + Sync {
    fn connection(&self) -> &ModelConnection;
    /// Run only on the assistant owner's background worker. Honor the original
    /// deadline/cancellation; this contract cannot preempt noncooperative code.
    fn respond(
        &self,
        request: &AssistantRequest,
        cancellation: &AssistantCancellation,
    ) -> Result<AssistantResponse, AssistantError>;
}

/// Single-use task owns its request independently of the session controller.
pub struct AssistantTask {
    request: AssistantRequest,
    connection: ModelConnection,
    cancellation: AssistantCancellation,
}

pub struct AssistantCompletion {
    cancellation: AssistantCancellation,
    result: Result<AssistantResponse, AssistantError>,
}

impl AssistantTask {
    /// Synchronous adapter entry; the owner must schedule it off UI/IBus threads.
    /// Consumes the task, performs no automatic retry, and preserves the original
    /// deadline including any time spent waiting in the owner's queue.
    pub fn run(self, provider: &dyn AssistantProvider) -> AssistantCompletion {
        let result = (|| {
            self.cancellation.check()?;
            if provider.connection() != &self.connection {
                return Err(AssistantError::ProviderMismatch);
            }
            self.request.validate()?;
            let response = provider.respond(&self.request, &self.cancellation);
            self.cancellation.check()?;
            let response = response?;
            response.validate_for(&self.request)?;
            Ok(response)
        })();
        AssistantCompletion {
            cancellation: self.cancellation,
            result,
        }
    }
}

struct Pending {
    cancellation: AssistantCancellation,
    messages: Vec<AssistantMessage>,
}

/// RAM-only controller. It reads no IME draft/history, settings, keys or files.
pub struct AssistantSession {
    config: AssistantConfig,
    history: Vec<AssistantMessage>,
    next_request: u64,
    pending: Option<Pending>,
}

impl AssistantSession {
    pub fn new(config: AssistantConfig) -> Result<Self, AssistantError> {
        config.validate()?;
        Ok(Self {
            config,
            history: vec![],
            next_request: 0,
            pending: None,
        })
    }
    pub fn config(&self) -> &AssistantConfig {
        &self.config
    }
    pub fn history(&self) -> &[AssistantMessage] {
        &self.history
    }
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub fn set_config(&mut self, mut config: AssistantConfig) -> Result<(), AssistantError> {
        if config.connection != self.config.connection {
            config.cloud_consent = false;
        }
        config.validate()?;
        if config != self.config {
            self.clear();
            self.config = config;
        }
        Ok(())
    }

    pub fn begin(&mut self, text: &str) -> Result<AssistantTask, AssistantError> {
        if !self.config.enabled {
            return Err(AssistantError::Disabled);
        }
        let connection = self
            .config
            .connection
            .as_ref()
            .ok_or(AssistantError::InvalidConfiguration)?;
        if connection.scope == ModelScope::Cloud && !self.config.cloud_consent {
            return Err(AssistantError::CloudConsentRequired);
        }
        if self.pending.is_some() {
            return Err(AssistantError::Busy);
        }
        if !bounded_text(text, MAX_MESSAGE_BYTES, MAX_MESSAGE_CHARS) {
            return Err(AssistantError::InvalidRequest);
        }
        let request_id = self
            .next_request
            .checked_add(1)
            .ok_or(AssistantError::SequenceExhausted)?;
        // Drop only complete old turns and only in the prospective request.
        // Failed or cancelled requests do not rewrite accepted history.
        let mut messages = self.history.clone();
        if messages.len() >= MAX_MESSAGES {
            messages.drain(..2);
        }
        messages.push(AssistantMessage {
            role: AssistantRole::User,
            text: text.into(),
        });
        while messages
            .iter()
            .map(|message| message.text.len())
            .sum::<usize>()
            > MAX_CONTEXT_BYTES
            && messages.len() > 1
        {
            messages.drain(..2);
        }
        let request = AssistantRequest {
            version: PROTOCOL_VERSION,
            request_id,
            messages: messages.clone(),
            policy: self.config.policy.clone(),
        };
        request.validate()?;
        let deadline = Instant::now()
            .checked_add(Duration::from_millis(self.config.policy.timeout_ms))
            .ok_or(AssistantError::InvalidConfiguration)?;
        let cancellation = AssistantCancellation(Arc::new(Lease {
            cancelled: PredictionCancellation::default(),
            deadline,
        }));
        self.next_request = request_id;
        self.pending = Some(Pending {
            cancellation: cancellation.clone(),
            messages,
        });
        Ok(AssistantTask {
            request,
            connection: connection.clone(),
            cancellation,
        })
    }

    pub fn finish(
        &mut self,
        completion: AssistantCompletion,
    ) -> Result<AssistantResponse, AssistantError> {
        let pending = self.pending.as_ref().ok_or(AssistantError::StaleResult)?;
        if !Arc::ptr_eq(&pending.cancellation.0, &completion.cancellation.0) {
            return Err(AssistantError::StaleResult);
        }
        let mut pending = self.pending.take().unwrap();
        pending.cancellation.check()?;
        let response = completion.result?;
        pending.messages.push(AssistantMessage {
            role: AssistantRole::Assistant,
            text: response.message.clone(),
        });
        self.history = pending.messages;
        Ok(response)
    }

    pub fn cancel(&mut self) {
        if let Some(pending) = self.pending.take() {
            pending.cancellation.cancel();
        }
    }
    pub fn clear(&mut self) {
        self.cancel();
        self.history.clear();
    }
}

impl Drop for AssistantSession {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests;
