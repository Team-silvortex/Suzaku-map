//! Silvortex's task-specific, explicitly configured native-client boundary.
//!
//! This preview is not selected by an IME/provider factory. Constructing these
//! protocol helpers neither registers a client nor enables cloud input.

pub mod discovery;
pub mod https;
pub mod identity;
pub mod login;
pub mod wire;

pub use identity::{CALLBACK_URI, callback_check};

/// The local deployment supplied for this integration, not a production default.
pub const LAN_ISSUER: &str = "https://id.silvortex.test:3443";
/// Application profile, distinct from the actual issued OIDC client identifier.
pub const REGISTRATION_PROFILE: &str = "suzaku_map_desktop";
/// Public native client registered for this LAN issuer on 2026-12-02. Not a secret
/// and not an identity, session, generation entitlement or production default.
pub const LAN_CLIENT_ID: &str = "svx_client_suzaku_map_desktop";
pub const PREVIEW_VERSION: &str = "silvortex-preview-2";

/// Explicit selection of the confirmed LAN registration. No discovery, login,
/// consent, filesystem access or persistent configuration changes occur here.
pub fn lan_registration() -> Result<identity::Registration, identity::IdentityError> {
    identity::Registration::registered(LAN_ISSUER, LAN_CLIENT_ID, CALLBACK_URI)
}

/// Never reuse this deployment's client ID for an arbitrary configured issuer.
pub fn registered_client_id(issuer: &str) -> Option<&'static str> {
    (issuer == LAN_ISSUER).then_some(LAN_CLIENT_ID)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lan_registration_is_exact_and_does_not_authorize_another_environment() {
        let registration = lan_registration().unwrap();
        assert_eq!(registration.issuer(), LAN_ISSUER);
        assert_eq!(registration.client_id(), LAN_CLIENT_ID);
        assert_eq!(registration.redirect_uri(), CALLBACK_URI);
        assert_eq!(registered_client_id(LAN_ISSUER), Some(LAN_CLIENT_ID));
        for other in [
            "https://id.silvortex.test:3443/",
            "https://id.silvortex.test",
            "https://other.example.invalid",
            "http://id.silvortex.test:3443",
        ] {
            assert_eq!(registered_client_id(other), None);
        }
    }
}
