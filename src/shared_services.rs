//! In-memory preparation for an optional shared cloud service; no production wiring.
//!
//! A future identity adapter must authenticate before replacing a verified session.
//! This gate performs no OIDC, token refresh, credential storage, networking or billing.
//! Revocation rejects late results; it cannot retract sent text, cancel backend work
//! or guarantee that server-side processing and charges stop.

use crate::languages::translation::{
    TranslationError, TranslationProvider, TranslationRequest, validate_translation_output,
};
use crate::prediction::{
    PredictionCancellation, PredictionError, PredictionProvider, PredictionRequest,
    PredictionResponse,
};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub mod platform;

/// Opaque, process-local binding, deliberately without identity data or serialization.
/// Each verified login creates a fresh marker, including login to the same account.
#[derive(Clone)]
pub struct SharedSessionHandle(Arc<()>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudCapability {
    Prediction,
    Translation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudAccessError {
    MissingSession,
    StaleSession,
    ExpiredSession,
    Unavailable,
}

impl std::fmt::Display for CloudAccessError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::MissingSession => "No shared cloud session is active",
            Self::StaleSession => "The shared cloud session binding is no longer current",
            Self::ExpiredSession => "The shared cloud session has expired",
            Self::Unavailable => "The shared cloud access gate is unavailable",
        })
    }
}

impl std::error::Error for CloudAccessError {}

struct Session {
    handle: SharedSessionHandle,
    valid_until: Instant,
}

struct Consent {
    enabled: bool,
    revision: Arc<()>,
}

impl Default for Consent {
    fn default() -> Self {
        Self {
            enabled: false,
            revision: Arc::new(()),
        }
    }
}

#[derive(Default)]
struct AccessState {
    session: Option<Session>,
    prediction: Consent,
    translation: Consent,
}

impl AccessState {
    fn bound_session(&self, handle: &SharedSessionHandle) -> Result<&Session, CloudAccessError> {
        let session = self
            .session
            .as_ref()
            .ok_or(CloudAccessError::MissingSession)?;
        if !Arc::ptr_eq(&session.handle.0, &handle.0) {
            return Err(CloudAccessError::StaleSession);
        }
        Ok(session)
    }

    fn current(&self, handle: &SharedSessionHandle) -> Result<(), CloudAccessError> {
        let session = self.bound_session(handle)?;
        if Instant::now() >= session.valid_until {
            return Err(CloudAccessError::ExpiredSession);
        }
        Ok(())
    }

    fn consent(&self, capability: CloudCapability) -> &Consent {
        match capability {
            CloudCapability::Prediction => &self.prediction,
            CloudCapability::Translation => &self.translation,
        }
    }
}

/// Separate opt-ins for prediction and explicit translation, closed by default.
/// Locks guard only local state and are never held across a backend call.
#[derive(Default)]
pub struct CloudAccessGate {
    state: Mutex<AccessState>,
}

impl CloudAccessGate {
    /// Only a future adapter that has verified identity and session validity may
    /// call this. The supplied deadline is not proof of authentication. Every
    /// accepted replacement clears both consents and invalidates all old handles.
    pub fn replace_verified_session(
        &self,
        valid_until: Instant,
    ) -> Result<SharedSessionHandle, CloudAccessError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| CloudAccessError::Unavailable)?;
        if Instant::now() >= valid_until {
            return Err(CloudAccessError::ExpiredSession);
        }
        let handle = SharedSessionHandle(Arc::new(()));
        *state = AccessState {
            session: Some(Session {
                handle: handle.clone(),
                valid_until,
            }),
            ..AccessState::default()
        };
        Ok(handle)
    }

    /// A stale UI handle cannot grant or revoke another session's access.
    /// Changing one capability invalidates only that capability's in-flight lease.
    pub fn set_consent(
        &self,
        handle: &SharedSessionHandle,
        capability: CloudCapability,
        enabled: bool,
    ) -> Result<(), CloudAccessError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| CloudAccessError::Unavailable)?;
        state.current(handle)?;
        let consent = match capability {
            CloudCapability::Prediction => &mut state.prediction,
            CloudCapability::Translation => &mut state.translation,
        };
        if consent.enabled != enabled {
            consent.enabled = enabled;
            consent.revision = Arc::new(());
        }
        Ok(())
    }

    /// Logout clears even an expired current session. An old UI binding cannot
    /// log out a different session.
    pub fn logout(&self, handle: &SharedSessionHandle) -> Result<(), CloudAccessError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| CloudAccessError::Unavailable)?;
        state.bound_session(handle)?;
        *state = AccessState::default();
        Ok(())
    }

    fn lease(
        &self,
        handle: &SharedSessionHandle,
        capability: CloudCapability,
    ) -> Result<Arc<()>, PredictionError> {
        let state = self
            .state
            .lock()
            .map_err(|_| PredictionError::Unavailable)?;
        state.current(handle).map_err(access_error)?;
        let consent = state.consent(capability);
        if !consent.enabled {
            return Err(PredictionError::CloudConsentRequired);
        }
        Ok(consent.revision.clone())
    }

    fn check_lease(
        &self,
        handle: &SharedSessionHandle,
        capability: CloudCapability,
        lease: &Arc<()>,
    ) -> Result<(), PredictionError> {
        let state = self
            .state
            .lock()
            .map_err(|_| PredictionError::Unavailable)?;
        state.current(handle).map_err(|error| match error {
            CloudAccessError::MissingSession | CloudAccessError::StaleSession => {
                PredictionError::Cancelled
            }
            other => access_error(other),
        })?;
        let consent = state.consent(capability);
        if !consent.enabled || !Arc::ptr_eq(&consent.revision, lease) {
            return Err(PredictionError::Cancelled);
        }
        Ok(())
    }
}

fn access_error(error: CloudAccessError) -> PredictionError {
    match error {
        CloudAccessError::MissingSession | CloudAccessError::ExpiredSession => {
            PredictionError::MissingCredentials
        }
        CloudAccessError::StaleSession => PredictionError::Cancelled,
        CloudAccessError::Unavailable => PredictionError::Unavailable,
    }
}

/// A backend bound to one verified session; construction grants no permission.
pub struct SharedPredictionProvider {
    gate: Arc<CloudAccessGate>,
    session: SharedSessionHandle,
    backend: Arc<dyn PredictionProvider>,
}

impl SharedPredictionProvider {
    pub fn new(
        gate: Arc<CloudAccessGate>,
        session: SharedSessionHandle,
        backend: Arc<dyn PredictionProvider>,
    ) -> Self {
        Self {
            gate,
            session,
            backend,
        }
    }
}

impl PredictionProvider for SharedPredictionProvider {
    fn predict(
        &self,
        request: &PredictionRequest,
        cancellation: &PredictionCancellation,
    ) -> Result<PredictionResponse, PredictionError> {
        cancellation.check()?;
        request.validate()?;
        let lease = self
            .gate
            .lease(&self.session, CloudCapability::Prediction)?;
        let result = self
            .backend
            .predict(request, cancellation)
            .and_then(|response| {
                response.validate_for(request)?;
                Ok(response)
            });
        cancellation.check()?;
        self.gate
            .check_lease(&self.session, CloudCapability::Prediction, &lease)?;
        result
    }
}

/// Explicit translation keeps its own validation and has no cancellation token in
/// the existing trait. Revocation discards its late result without stopping I/O.
pub struct SharedTranslationProvider {
    gate: Arc<CloudAccessGate>,
    session: SharedSessionHandle,
    backend: Arc<dyn TranslationProvider>,
}

impl SharedTranslationProvider {
    pub fn new(
        gate: Arc<CloudAccessGate>,
        session: SharedSessionHandle,
        backend: Arc<dyn TranslationProvider>,
    ) -> Self {
        Self {
            gate,
            session,
            backend,
        }
    }
}

impl TranslationProvider for SharedTranslationProvider {
    fn translate(&self, request: &TranslationRequest) -> Result<String, TranslationError> {
        request.validate()?;
        let lease = self
            .gate
            .lease(&self.session, CloudCapability::Translation)?;
        let result = self
            .backend
            .translate(request)
            .and_then(validate_translation_output)
            .and_then(|text| {
                request.validate_target_script(&text)?;
                request.validate_question_form(&text)?;
                Ok(text)
            });
        self.gate
            .check_lease(&self.session, CloudCapability::Translation, &lease)?;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn established_session_expiry_closes_access_and_invalidates_existing_leases() {
        let gate = CloudAccessGate::default();
        let handle = gate
            .replace_verified_session(Instant::now() + Duration::from_secs(60))
            .unwrap();
        gate.set_consent(&handle, CloudCapability::Prediction, true)
            .unwrap();
        gate.set_consent(&handle, CloudCapability::Translation, true)
            .unwrap();
        let prediction = gate.lease(&handle, CloudCapability::Prediction).unwrap();
        let translation = gate.lease(&handle, CloudCapability::Translation).unwrap();
        // Set only the private deadline; no clock sleeps or public testing hooks.
        gate.state
            .lock()
            .unwrap()
            .session
            .as_mut()
            .unwrap()
            .valid_until = Instant::now();
        assert_eq!(
            gate.set_consent(&handle, CloudCapability::Prediction, true),
            Err(CloudAccessError::ExpiredSession)
        );
        for (capability, lease) in [
            (CloudCapability::Prediction, prediction),
            (CloudCapability::Translation, translation),
        ] {
            assert_eq!(
                gate.lease(&handle, capability),
                Err(PredictionError::MissingCredentials)
            );
            assert_eq!(
                gate.check_lease(&handle, capability, &lease),
                Err(PredictionError::MissingCredentials)
            );
        }
        assert_eq!(gate.logout(&handle), Ok(()));
        assert_eq!(
            gate.set_consent(&handle, CloudCapability::Prediction, true),
            Err(CloudAccessError::MissingSession)
        );
        assert_eq!(
            gate.lease(&handle, CloudCapability::Translation),
            Err(PredictionError::MissingCredentials)
        );
    }

    #[test]
    fn poisoned_gate_never_recovers_permissions() {
        let gate = CloudAccessGate::default();
        let handle = gate
            .replace_verified_session(Instant::now() + Duration::from_secs(60))
            .unwrap();
        gate.set_consent(&handle, CloudCapability::Prediction, true)
            .unwrap();
        let lease = gate.lease(&handle, CloudCapability::Prediction).unwrap();
        let _ = std::panic::catch_unwind(|| {
            let _guard = gate.state.lock().unwrap();
            panic!("synthetic mutex poison");
        });
        assert!(matches!(
            gate.replace_verified_session(Instant::now() + Duration::from_secs(60)),
            Err(CloudAccessError::Unavailable)
        ));
        assert_eq!(
            gate.set_consent(&handle, CloudCapability::Prediction, true),
            Err(CloudAccessError::Unavailable)
        );
        assert_eq!(gate.logout(&handle), Err(CloudAccessError::Unavailable));
        assert_eq!(
            gate.lease(&handle, CloudCapability::Prediction),
            Err(PredictionError::Unavailable)
        );
        assert_eq!(
            gate.lease(&handle, CloudCapability::Translation),
            Err(PredictionError::Unavailable)
        );
        assert_eq!(
            gate.check_lease(&handle, CloudCapability::Prediction, &lease),
            Err(PredictionError::Unavailable)
        );
    }
}
