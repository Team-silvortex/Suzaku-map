//! Native public-client login orchestration for an explicitly registered app.
//!
//! Run only on a synchronous worker after an explicit login action. This module
//! never launches a browser itself, persists credentials, refreshes a session,
//! grants inference permissions, or enables either cloud consent switch.

use super::{
    discovery::{Discovery, DiscoveryError},
    https::{HttpError, HttpsConfig, HttpsTransport, MAX_REQUEST_BYTES},
    identity::{IdentityError, PendingLogin, Registration, VerifiedSession},
};
use crate::prediction::PredictionCancellation;
use serde::{Deserialize, de::IgnoredAny};
use std::time::{Duration, Instant, SystemTime};

const DISCOVERY_PATH: &str = "/.well-known/openid-configuration";
const MAX_LOGIN_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_TOKEN_ERROR_BYTES: usize = 64 * 1024;

/// The application must open the URL in the system browser, not a WebView or
/// shell command. The URL contains transaction secrets: never log or display it
/// in diagnostics. Implementations must return promptly after launching.
pub trait BrowserLauncher {
    fn open(&self, authorization_url: &str) -> Result<(), BrowserLaunchError>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrowserLaunchError {
    Unavailable,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginStage {
    Discovery,
    TokenExchange,
    SigningKeys,
}

/// OAuth/OIDC errors are not inference-gateway errors. Never retain the remote
/// error_description, error_uri, response body, code, or any token here.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OidcTokenError {
    InvalidRequest,
    InvalidClient,
    InvalidGrant,
    UnauthorizedClient,
    UnsupportedGrantType,
    InvalidScope,
    ServerError,
    TemporarilyUnavailable,
}

/// Every error consists only of fixed categories. In particular, neither Debug
/// nor Display can expose a source HTTP error, browser URL or response body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginError {
    InvalidDeadline,
    DeadlineElapsed,
    Cancelled,
    Transport { stage: LoginStage, error: HttpError },
    HttpStatus(LoginStage),
    Discovery(DiscoveryError),
    Identity(IdentityError),
    Browser(BrowserLaunchError),
    TokenEndpoint(OidcTokenError),
    InvalidTokenError,
    TokenResponseNotCacheSafe,
}

impl std::fmt::Display for LoginError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidDeadline => "shared_login_invalid_deadline",
            Self::DeadlineElapsed => "shared_login_deadline_elapsed",
            Self::Cancelled => "shared_login_cancelled",
            Self::Transport { .. } => "shared_login_https_failed",
            Self::HttpStatus(_) => "shared_login_unexpected_http_status",
            Self::Discovery(_) => "shared_login_discovery_rejected",
            Self::Identity(_) => "shared_login_identity_rejected",
            Self::Browser(_) => "shared_login_browser_unavailable",
            Self::TokenEndpoint(_) => "shared_login_token_endpoint_rejected",
            Self::InvalidTokenError => "shared_login_token_error_rejected",
            Self::TokenResponseNotCacheSafe => "shared_login_token_response_not_cache_safe",
        })
    }
}

impl std::error::Error for LoginError {}

/// Complete one interactive authorization-code transaction. There is at most
/// one discovery GET, one token POST and one signing-key GET; failures are not
/// retried. The fixed loopback listener is held before `browser.open` runs.
///
/// Registration must be the exact configuration returned by the platform. The
/// HTTPS config may add an explicit public CA or lab-only connection IP, but
/// cannot change the issuer, endpoint origin or certificate verification.
/// Missing registration fails before any network, callback or browser activity.
pub fn login(
    registration: Option<Registration>,
    config: HttpsConfig,
    browser: &(impl BrowserLauncher + ?Sized),
    timeout: Duration,
    cancellation: Option<&PredictionCancellation>,
) -> Result<VerifiedSession, LoginError> {
    let registration =
        registration.ok_or(LoginError::Identity(IdentityError::MissingRegistration))?;
    let deadline = transaction_deadline(timeout)?;
    check(deadline, cancellation)?;
    checked_endpoint(
        &config,
        &format!("{}{DISCOVERY_PATH}", registration.issuer()),
    )?;
    let discovery_transport =
        HttpsTransport::new(config.clone()).map_err(|error| LoginError::Transport {
            stage: LoginStage::Discovery,
            error,
        })?;
    let response = discovery_transport
        .get(
            DISCOVERY_PATH,
            None,
            remaining(deadline, cancellation)?,
            cancellation,
        )
        .map_err(|error| LoginError::Transport {
            stage: LoginStage::Discovery,
            error,
        })?;
    check(deadline, cancellation)?;
    if response.status != 200 {
        return Err(LoginError::HttpStatus(LoginStage::Discovery));
    }
    let metadata =
        Discovery::parse(&response.body, registration.issuer()).map_err(LoginError::Discovery)?;

    // Reuse the HTTPS transport's strict lexical checks for every discovered
    // endpoint before opening the browser. In particular this also proves that
    // the supplied HTTPS config is bound to the registration's issuer origin.
    checked_endpoint(&config, &metadata.authorization_endpoint)?;
    let token_path = checked_endpoint(&config, &metadata.token_endpoint)?;
    let jwks_path = checked_endpoint(&config, &metadata.jwks_uri)?;
    let config = config
        .with_discovered_endpoint(&metadata.token_endpoint)
        .and_then(|config| config.with_discovered_endpoint(&metadata.jwks_uri))
        .map_err(|_| LoginError::Identity(IdentityError::InvalidEndpoint))?;
    let transport = HttpsTransport::new(config).map_err(|error| LoginError::Transport {
        stage: LoginStage::TokenExchange,
        error,
    })?;
    check(deadline, cancellation)?;
    let pending = PendingLogin::begin_until(
        Some(registration),
        &metadata.authorization_endpoint,
        deadline,
    )
    .map_err(LoginError::Identity)?;
    check(deadline, cancellation)?;
    browser
        .open(pending.authorization_url())
        .map_err(LoginError::Browser)?;
    check(deadline, cancellation)?;
    let grant = pending
        .receive_cancellable(cancellation)
        .map_err(LoginError::Identity)?;
    check(deadline, cancellation)?;
    let form = encode_token_form(&grant.token_form().map_err(LoginError::Identity)?)?;
    let token_response = transport
        .post_form(
            &token_path,
            &form,
            remaining(deadline, cancellation)?,
            cancellation,
        )
        .map_err(|error| LoginError::Transport {
            stage: LoginStage::TokenExchange,
            error,
        })?;
    // Anchor monotonic time before reading the wall clock. Fetching/validating
    // JWKS cannot extend either token lifetime by adding its network latency.
    let received_at = Instant::now();
    let received_wall_time = SystemTime::now();
    check(deadline, cancellation)?;
    if token_response.status != 200 {
        return Err(parse_token_error(&token_response.body)
            .map(LoginError::TokenEndpoint)
            .unwrap_or(LoginError::InvalidTokenError));
    }
    // OAuth token responses must not be stored in intermediary caches. The
    // transport itself has no response cache or persistent cookie jar.
    if !contains_no_store(token_response.cache_control.as_deref()) {
        return Err(LoginError::TokenResponseNotCacheSafe);
    }
    let jwks_response = transport
        .get(
            &jwks_path,
            None,
            remaining(deadline, cancellation)?,
            cancellation,
        )
        .map_err(|error| LoginError::Transport {
            stage: LoginStage::SigningKeys,
            error,
        })?;
    check(deadline, cancellation)?;
    if jwks_response.status != 200 {
        return Err(LoginError::HttpStatus(LoginStage::SigningKeys));
    }
    let session = grant
        .verify_token_response(
            &token_response.body,
            &jwks_response.body,
            received_wall_time,
            received_at,
        )
        .map_err(LoginError::Identity)?;
    check(deadline, cancellation)?;
    if Instant::now() >= session.valid_until() {
        return Err(LoginError::Identity(IdentityError::Expired));
    }
    Ok(session)
}

fn transaction_deadline(timeout: Duration) -> Result<Instant, LoginError> {
    if timeout.is_zero() || timeout > MAX_LOGIN_TIMEOUT {
        return Err(LoginError::InvalidDeadline);
    }
    Instant::now()
        .checked_add(timeout)
        .ok_or(LoginError::InvalidDeadline)
}

fn check(
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<(), LoginError> {
    if cancellation.is_some_and(PredictionCancellation::is_cancelled) {
        Err(LoginError::Cancelled)
    } else if Instant::now() >= deadline {
        Err(LoginError::DeadlineElapsed)
    } else {
        Ok(())
    }
}

fn remaining(
    deadline: Instant,
    cancellation: Option<&PredictionCancellation>,
) -> Result<Duration, LoginError> {
    check(deadline, cancellation)?;
    deadline
        .checked_duration_since(Instant::now())
        .filter(|remaining| !remaining.is_zero())
        .ok_or(LoginError::DeadlineElapsed)
}

fn checked_endpoint(config: &HttpsConfig, endpoint: &str) -> Result<String, LoginError> {
    config
        .clone()
        .with_discovered_endpoint(endpoint)
        .map_err(|_| LoginError::Identity(IdentityError::InvalidEndpoint))?;
    reqwest::Url::parse(endpoint)
        .map(|url| url.path().to_owned())
        .map_err(|_| LoginError::Identity(IdentityError::InvalidEndpoint))
}

/// Url's form codec percent-encodes separators, literal plus signs and UTF-8.
/// No caller-controlled URL or credential is used as an encoder base URL.
fn encode_token_form(fields: &[(&str, &str); 5]) -> Result<Vec<u8>, LoginError> {
    let mut encoder = reqwest::Url::parse("http://localhost/")
        .map_err(|_| LoginError::Identity(IdentityError::InvalidTokenResponse))?;
    encoder
        .query_pairs_mut()
        .extend_pairs(fields.iter().copied());
    let body = encoder
        .query()
        .ok_or(LoginError::Identity(IdentityError::InvalidTokenResponse))?
        .as_bytes()
        .to_vec();
    if body.len() > MAX_REQUEST_BYTES {
        return Err(LoginError::Identity(IdentityError::InvalidTokenResponse));
    }
    Ok(body)
}

fn contains_no_store(cache_control: Option<&str>) -> bool {
    cache_control.is_some_and(|value| {
        value
            .split(',')
            .any(|directive| directive.trim().eq_ignore_ascii_case("no-store"))
    })
}

fn parse_token_error(body: &[u8]) -> Option<OidcTokenError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct TokenError {
        error: OidcTokenError,
        #[serde(default, rename = "error_description")]
        _description: Option<IgnoredAny>,
        #[serde(default, rename = "error_uri")]
        _uri: Option<IgnoredAny>,
    }
    if body.is_empty() || body.len() > MAX_TOKEN_ERROR_BYTES {
        return None;
    }
    serde_json::from_slice::<TokenError>(body)
        .ok()
        .map(|response| response.error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct NeverOpen(AtomicUsize);

    impl BrowserLauncher for NeverOpen {
        fn open(&self, _authorization_url: &str) -> Result<(), BrowserLaunchError> {
            self.0.fetch_add(1, Ordering::Relaxed);
            Err(BrowserLaunchError::Rejected)
        }
    }

    fn registration() -> Registration {
        Registration::registered(
            "https://identity.example.invalid",
            "synthetic-suzaku-client",
            super::super::identity::CALLBACK_URI,
        )
        .unwrap()
    }

    fn config() -> HttpsConfig {
        HttpsConfig::new("https://identity.example.invalid").unwrap()
    }

    #[test]
    fn missing_registration_never_opens_browser_or_attempts_discovery() {
        let browser = NeverOpen(AtomicUsize::new(0));
        let result = login(None, config(), &browser, Duration::from_secs(5), None);
        assert!(matches!(
            result,
            Err(LoginError::Identity(IdentityError::MissingRegistration))
        ));
        assert_eq!(browser.0.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn pre_cancelled_transaction_has_no_browser_or_network_work() {
        let cancellation = PredictionCancellation::default();
        cancellation.cancel();
        let browser = NeverOpen(AtomicUsize::new(0));
        let result = login(
            Some(registration()),
            config(),
            &browser,
            Duration::from_secs(5),
            Some(&cancellation),
        );
        assert!(matches!(result, Err(LoginError::Cancelled)));
        assert_eq!(browser.0.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn invalid_total_budget_is_rejected_before_browser_or_network() {
        for timeout in [Duration::ZERO, Duration::from_secs(301)] {
            let browser = NeverOpen(AtomicUsize::new(0));
            let result = login(Some(registration()), config(), &browser, timeout, None);
            assert!(matches!(result, Err(LoginError::InvalidDeadline)));
            assert_eq!(browser.0.load(Ordering::Relaxed), 0);
        }
    }

    #[test]
    fn config_origin_mismatch_is_rejected_before_any_discovery_request() {
        let browser = NeverOpen(AtomicUsize::new(0));
        let result = login(
            Some(registration()),
            HttpsConfig::new("https://other.example.invalid").unwrap(),
            &browser,
            Duration::from_secs(5),
            None,
        );
        assert!(matches!(
            result,
            Err(LoginError::Identity(IdentityError::InvalidEndpoint))
        ));
        assert_eq!(browser.0.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn absolute_deadline_and_cancellation_are_checked_at_each_boundary() {
        let now = Instant::now();
        assert_eq!(check(now, None), Err(LoginError::DeadlineElapsed));
        assert_eq!(remaining(now, None), Err(LoginError::DeadlineElapsed));
        let cancellation = PredictionCancellation::default();
        cancellation.cancel();
        assert_eq!(check(now, Some(&cancellation)), Err(LoginError::Cancelled));
        let deadline = transaction_deadline(Duration::from_secs(1)).unwrap();
        assert!(remaining(deadline, None).unwrap() <= Duration::from_secs(1));
    }

    #[test]
    fn token_form_has_exact_fields_and_escapes_untrusted_code_separators() {
        let fields = [
            ("grant_type", "authorization_code"),
            ("client_id", "synthetic+client"),
            ("redirect_uri", super::super::identity::CALLBACK_URI),
            ("code", "synthetic &+%=中文\r\ncode"),
            ("code_verifier", "synthetic_verifier-123"),
        ];
        let body = encode_token_form(&fields).unwrap();
        assert!(!body.contains(&b'\r'));
        assert!(!body.contains(&b'\n'));
        let mut url = reqwest::Url::parse("http://localhost/").unwrap();
        url.set_query(Some(std::str::from_utf8(&body).unwrap()));
        let decoded: Vec<_> = url.query_pairs().collect();
        assert_eq!(decoded.len(), 5);
        for ((key, value), expected) in decoded.iter().zip(fields) {
            assert_eq!((key.as_ref(), value.as_ref()), expected);
        }
        for forbidden in ["client_secret", "refresh_token", "resource", "audience"] {
            assert!(!decoded.iter().any(|(key, _)| key == forbidden));
        }
    }

    #[test]
    fn complete_encoded_form_is_bounded_not_just_original_code() {
        let code = "&".repeat(MAX_REQUEST_BYTES / 2);
        assert!(
            encode_token_form(&[
                ("grant_type", "authorization_code"),
                ("client_id", "synthetic"),
                ("redirect_uri", super::super::identity::CALLBACK_URI),
                ("code", &code),
                ("code_verifier", "synthetic"),
            ])
            .is_err()
        );
    }

    #[test]
    fn discovered_endpoints_cannot_escape_origin_or_normalize_unsafe_paths() {
        let config = config();
        assert_eq!(
            checked_endpoint(&config, "https://identity.example.invalid/oidc/token").unwrap(),
            "/oidc/token"
        );
        for endpoint in [
            "https://other.example.invalid/token",
            "http://identity.example.invalid/token",
            "https://identity.example.invalid/a/../token",
            "https://identity.example.invalid/%74oken",
            "https://identity.example.invalid/token?resource=other",
            "https://identity.example.invalid/token#fragment",
            "https://identity.example.invalid//token",
        ] {
            assert!(checked_endpoint(&config, endpoint).is_err());
        }
    }

    #[test]
    fn oauth_errors_are_typed_without_retaining_description_or_uri() {
        for (name, expected) in [
            ("invalid_request", OidcTokenError::InvalidRequest),
            ("invalid_client", OidcTokenError::InvalidClient),
            ("invalid_grant", OidcTokenError::InvalidGrant),
            ("unauthorized_client", OidcTokenError::UnauthorizedClient),
            (
                "unsupported_grant_type",
                OidcTokenError::UnsupportedGrantType,
            ),
            ("invalid_scope", OidcTokenError::InvalidScope),
            ("server_error", OidcTokenError::ServerError),
            (
                "temporarily_unavailable",
                OidcTokenError::TemporarilyUnavailable,
            ),
        ] {
            let bytes = serde_json::to_vec(&serde_json::json!({
                "error": name,
                "error_description": "synthetic-private-description",
                "error_uri": "https://example.invalid/synthetic-private-uri"
            }))
            .unwrap();
            let error = parse_token_error(&bytes).unwrap();
            assert_eq!(error, expected);
            let display = format!(
                "{:?} {}",
                LoginError::TokenEndpoint(error),
                LoginError::TokenEndpoint(error)
            );
            assert!(!display.contains("synthetic-private"));
            assert!(!display.contains("example.invalid"));
        }
    }

    #[test]
    fn malformed_gateway_unknown_duplicate_and_oversize_errors_are_not_oidc() {
        for bytes in [
            &b"{\"error\":{\"code\":\"permission_denied\"}}"[..],
            &b"{\"error\":\"synthetic_unknown\"}"[..],
            &b"{\"error\":\"invalid_grant\",\"error\":\"invalid_client\"}"[..],
            &b"{\"error\":\"invalid_grant\",\"access_token\":\"synthetic\"}"[..],
            &b"{\"error\":\"invalid_grant\"} trailing"[..],
        ] {
            assert_eq!(parse_token_error(bytes), None);
        }
        assert_eq!(
            parse_token_error(&vec![b' '; MAX_TOKEN_ERROR_BYTES + 1]),
            None
        );
    }

    #[test]
    fn token_cache_policy_requires_a_real_no_store_directive() {
        assert!(contains_no_store(Some("no-store")));
        assert!(contains_no_store(Some("private, NO-STORE, max-age=0")));
        for value in [
            None,
            Some("no-cache"),
            Some("x-no-store"),
            Some("no-store=1"),
        ] {
            assert!(!contains_no_store(value));
        }
    }
}
