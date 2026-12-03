//! Unwired native public-client identity core. No browser or HTTP client is run.
//!
//! Registration is a caller-verified public configuration, not something this
//! module discovers or creates. A login, signed ID token, and opaque access token
//! never grant candidate/translation consent or server-side entitlements.

#[path = "callback.rs"]
mod callback;
pub use callback::{LoopbackCallback, callback_check};

use crate::prediction::PredictionCancellation;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{
    digest, hmac,
    rand::{SecureRandom, SystemRandom},
    signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents},
};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use std::{
    fmt,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const CALLBACK_URI: &str = "http://127.0.0.1:43821/oidc/callback";
const MAX_TOKEN_BODY: usize = 64 * 1024;
const MAX_JWKS_BODY: usize = 64 * 1024;
const MAX_SESSION_SECONDS: u64 = 900;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityError {
    MissingRegistration,
    InvalidRegistration,
    InvalidEndpoint,
    InvalidDeadline,
    RandomnessUnavailable,
    CallbackUnavailable,
    CallbackRejected,
    CallbackTimeout,
    CallbackConsumed,
    Cancelled,
    AuthorizationDenied,
    InvalidTokenResponse,
    InvalidSigningKeys,
    InvalidIdToken,
    Expired,
    ClockUnavailable,
}

impl fmt::Display for IdentityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::MissingRegistration => "Suzaku OIDC client is not registered",
            Self::InvalidRegistration => "Suzaku OIDC registration is invalid",
            Self::InvalidEndpoint => "Suzaku OIDC endpoint is invalid",
            Self::InvalidDeadline => "Suzaku OIDC deadline is invalid",
            Self::RandomnessUnavailable => "Suzaku OIDC secure randomness is unavailable",
            Self::CallbackUnavailable => "Suzaku fixed loopback callback is unavailable",
            Self::CallbackRejected => "Suzaku OIDC callback was rejected",
            Self::CallbackTimeout => "Suzaku OIDC callback timed out",
            Self::CallbackConsumed => "Suzaku OIDC callback was already consumed",
            Self::Cancelled => "Suzaku OIDC login was cancelled",
            Self::AuthorizationDenied => "Suzaku OIDC authorization was not completed",
            Self::InvalidTokenResponse => "Suzaku OIDC token response was rejected",
            Self::InvalidSigningKeys => "Suzaku OIDC signing keys were rejected",
            Self::InvalidIdToken => "Suzaku OIDC ID token was rejected",
            Self::Expired => "Suzaku OIDC transaction or session expired",
            Self::ClockUnavailable => "Suzaku OIDC clock is unavailable",
        })
    }
}
impl std::error::Error for IdentityError {}

/// No Debug, Display, Clone or serialization: exposure is explicit at wire use.
struct Secret(String);

/// Public configuration confirmed as registered for Suzaku, never another app.
#[derive(Clone)]
pub struct Registration {
    issuer: String,
    client_id: String,
    redirect_uri: String,
}

impl Registration {
    /// The caller must first confirm this exact client/callback was registered
    /// for Suzaku. Supplying nonempty strings does not establish that fact.
    pub fn registered(
        issuer: &str,
        client_id: &str,
        redirect_uri: &str,
    ) -> Result<Self, IdentityError> {
        let url = https_url(issuer).map_err(|_| IdentityError::InvalidRegistration)?;
        if url.path() != "/"
            || issuer != url.origin().ascii_serialization()
            || !visible(client_id, 255)
            || redirect_uri != CALLBACK_URI
        {
            return Err(IdentityError::InvalidRegistration);
        }
        Ok(Self {
            issuer: issuer.into(),
            client_id: client_id.into(),
            redirect_uri: redirect_uri.into(),
        })
    }
    pub fn issuer(&self) -> &str {
        &self.issuer
    }
    pub fn client_id(&self) -> &str {
        &self.client_id
    }
    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }
}

pub struct PendingLogin {
    registration: Registration,
    callback: LoopbackCallback,
    state: Secret,
    nonce: Secret,
    verifier: Secret,
    authorization_url: reqwest::Url,
    deadline: Instant,
}

impl PendingLogin {
    /// Missing registration fails before binding, randomness or browser work.
    /// The endpoint must come from independently TLS/issuer-verified discovery.
    pub fn begin(
        registration: Option<Registration>,
        authorization_endpoint: &str,
        timeout: Duration,
    ) -> Result<Self, IdentityError> {
        if registration.is_none() {
            return Err(IdentityError::MissingRegistration);
        }
        if timeout.is_zero() || timeout > Duration::from_secs(300) {
            return Err(IdentityError::InvalidDeadline);
        }
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(IdentityError::InvalidDeadline)?;
        Self::begin_until(registration, authorization_endpoint, deadline)
    }

    /// Use one caller-owned absolute deadline for discovery, browser callback
    /// and token exchange. This factory must never extend that transaction.
    pub fn begin_until(
        registration: Option<Registration>,
        authorization_endpoint: &str,
        deadline: Instant,
    ) -> Result<Self, IdentityError> {
        let registration = registration.ok_or(IdentityError::MissingRegistration)?;
        if deadline
            .checked_duration_since(Instant::now())
            .filter(|remaining| !remaining.is_zero() && *remaining <= Duration::from_secs(300))
            .is_none()
        {
            return Err(IdentityError::InvalidDeadline);
        }
        let endpoint = same_origin_endpoint(&registration, authorization_endpoint)?;
        // Hold the exact port before creating any transaction or authorization URL.
        let callback = LoopbackCallback::bind_fixed_until(deadline)?;
        let state = random_secret()?;
        let nonce = random_secret()?;
        let verifier = random_secret()?;
        // Entropy generation and local binding also consume the same budget.
        if Instant::now() >= deadline {
            return Err(IdentityError::Expired);
        }
        let authorization_url =
            authorization_url(endpoint, &registration, &state.0, &nonce.0, &verifier.0);
        Ok(Self {
            registration,
            callback,
            state,
            nonce,
            verifier,
            authorization_url,
            deadline,
        })
    }

    /// Open only after an explicit user action. This core never opens a browser.
    pub fn authorization_url(&self) -> &str {
        self.authorization_url.as_str()
    }

    /// Consume one transaction. Dropping/cancelling it closes its listener.
    pub fn receive(self) -> Result<AuthorizationGrant, IdentityError> {
        self.receive_cancellable(None)
    }

    /// Cancellation is one-way and dropping the consumed transaction closes
    /// only its own listener; no browser or other login is modified.
    pub fn receive_cancellable(
        mut self,
        cancellation: Option<&PredictionCancellation>,
    ) -> Result<AuthorizationGrant, IdentityError> {
        if cancellation.is_some_and(PredictionCancellation::is_cancelled) {
            return Err(IdentityError::Cancelled);
        }
        if Instant::now() >= self.deadline {
            return Err(IdentityError::Expired);
        }
        let code = match cancellation {
            Some(cancellation) => self.callback.wait_cancellable(
                &self.state.0,
                self.registration.issuer(),
                Some(cancellation),
            ),
            None => self
                .callback
                .wait(&self.state.0, self.registration.issuer()),
        }?;
        if cancellation.is_some_and(PredictionCancellation::is_cancelled) {
            return Err(IdentityError::Cancelled);
        }
        if Instant::now() >= self.deadline {
            return Err(IdentityError::Expired);
        }
        Ok(AuthorizationGrant {
            registration: self.registration,
            nonce: self.nonce,
            verifier: self.verifier,
            code: Secret(code),
            received_at: Instant::now(),
            deadline: self.deadline,
        })
    }
}

/// One code-flow grant; consuming verification prevents local token replay.
/// This object performs no HTTP request and must never enter logs or storage.
pub struct AuthorizationGrant {
    registration: Registration,
    nonce: Secret,
    verifier: Secret,
    code: Secret,
    received_at: Instant,
    deadline: Instant,
}

impl AuthorizationGrant {
    /// POST this form only to the separately verified token endpoint over TLS.
    /// The public client uses authentication `none`: no secret or refresh grant.
    pub fn token_form(&self) -> Result<[(&str, &str); 5], IdentityError> {
        if Instant::now() >= self.deadline {
            return Err(IdentityError::Expired);
        }
        Ok([
            ("grant_type", "authorization_code"),
            ("client_id", self.registration.client_id()),
            ("redirect_uri", self.registration.redirect_uri()),
            ("code", &self.code.0),
            ("code_verifier", &self.verifier.0),
        ])
    }

    /// Verify only a token endpoint response and JWKS fetched through trusted
    /// discovery/TLS. `now` and `received` are application-owned clocks, never
    /// response fields. JWKS acquisition and token exchange remain caller work.
    pub fn verify_token_response(
        self,
        raw: &[u8],
        jwks: &[u8],
        now: SystemTime,
        received: Instant,
    ) -> Result<VerifiedSession, IdentityError> {
        let monotonic_now = Instant::now();
        if monotonic_now >= self.deadline || received < self.received_at || received > monotonic_now
        {
            return Err(IdentityError::Expired);
        }
        let response =
            strict_json(raw, MAX_TOKEN_BODY).map_err(|_| IdentityError::InvalidTokenResponse)?;
        let response = response
            .as_object()
            .ok_or(IdentityError::InvalidTokenResponse)?;
        if response.contains_key("refresh_token") || response.contains_key("error") {
            return Err(IdentityError::InvalidTokenResponse);
        }
        let access = string(response, "access_token").ok_or(IdentityError::InvalidTokenResponse)?;
        let id_token = string(response, "id_token").ok_or(IdentityError::InvalidTokenResponse)?;
        let token_type =
            string(response, "token_type").ok_or(IdentityError::InvalidTokenResponse)?;
        let expires = response
            .get("expires_in")
            .and_then(Value::as_u64)
            .ok_or(IdentityError::InvalidTokenResponse)?;
        if !visible(access, 8192)
            || access == id_token
            || !token_type.eq_ignore_ascii_case("Bearer")
            || !(1..=MAX_SESSION_SECONDS).contains(&expires)
            || response
                .get("scope")
                .is_some_and(|scope| scope.as_str() != Some("openid"))
        {
            return Err(IdentityError::InvalidTokenResponse);
        }
        let claims = verify_id_token(id_token, jwks)?;
        let wall_now = now
            .duration_since(UNIX_EPOCH)
            .map_err(|_| IdentityError::ClockUnavailable)?;
        let unix_now = wall_now.as_secs();
        let (subject, id_remaining) = validate_claims(
            &claims,
            &self.registration,
            &self.nonce.0,
            access,
            &self.code.0,
            unix_now,
        )?;
        // Count access lifetime conservatively from callback receipt (before
        // exchange), rather than extending it by HTTP/JWKS latency.
        let access_until = self
            .received_at
            .checked_add(Duration::from_secs(expires))
            .ok_or(IdentityError::Expired)?;
        let id_expiry = unix_now
            .checked_add(id_remaining)
            .ok_or(IdentityError::Expired)?;
        let id_until = received
            .checked_add(id_remaining_duration(id_expiry, wall_now)?)
            .ok_or(IdentityError::Expired)?;
        let valid_until = access_until.min(id_until);
        check_session_publication(self.deadline, valid_until, Instant::now())?;
        Ok(VerifiedSession {
            issuer: self.registration.issuer,
            subject,
            access_token: Secret(access.into()),
            valid_until,
        })
    }
}

/// Process-memory identity and opaque access token. No persistence/serialization.
/// It does not grant either user consent or remote generation authorization.
pub struct VerifiedSession {
    issuer: String,
    subject: String,
    access_token: Secret,
    valid_until: Instant,
}
impl VerifiedSession {
    pub fn issuer(&self) -> &str {
        &self.issuer
    }
    pub fn subject(&self) -> &str {
        &self.subject
    }
    pub fn valid_until(&self) -> Instant {
        self.valid_until
    }
    pub fn with_access_token<T>(
        &self,
        use_token: impl FnOnce(&str) -> T,
    ) -> Result<T, IdentityError> {
        if Instant::now() >= self.valid_until {
            return Err(IdentityError::Expired);
        }
        Ok(use_token(&self.access_token.0))
    }
}

fn visible(value: &str, limit: usize) -> bool {
    !value.is_empty() && value.len() <= limit && value.bytes().all(|byte| byte.is_ascii_graphic())
}

fn id_remaining_duration(expiry: u64, wall_now: Duration) -> Result<Duration, IdentityError> {
    Duration::from_secs(expiry)
        .checked_sub(wall_now)
        .filter(|remaining| !remaining.is_zero())
        .ok_or(IdentityError::Expired)
}

fn check_session_publication(
    transaction_deadline: Instant,
    session_deadline: Instant,
    now: Instant,
) -> Result<(), IdentityError> {
    if now >= transaction_deadline || now >= session_deadline {
        Err(IdentityError::Expired)
    } else {
        Ok(())
    }
}

fn https_url(raw: &str) -> Result<reqwest::Url, IdentityError> {
    if raw.len() > 2048 || !visible(raw, 2048) || raw.contains(['\\', '?', '#', '@']) {
        return Err(IdentityError::InvalidEndpoint);
    }
    let url = reqwest::Url::parse(raw).map_err(|_| IdentityError::InvalidEndpoint)?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port() == Some(0)
    {
        return Err(IdentityError::InvalidEndpoint);
    }
    Ok(url)
}

fn same_origin_endpoint(
    registration: &Registration,
    endpoint: &str,
) -> Result<reqwest::Url, IdentityError> {
    let endpoint = https_url(endpoint)?;
    if endpoint.origin() != https_url(registration.issuer())?.origin() {
        return Err(IdentityError::InvalidEndpoint);
    }
    Ok(endpoint)
}

fn random_secret() -> Result<Secret, IdentityError> {
    let mut bytes = [0_u8; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| IdentityError::RandomnessUnavailable)?;
    Ok(Secret(URL_SAFE_NO_PAD.encode(bytes)))
}

fn authorization_url(
    mut endpoint: reqwest::Url,
    registration: &Registration,
    state: &str,
    nonce: &str,
    verifier: &str,
) -> reqwest::Url {
    endpoint.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", registration.client_id()),
        ("redirect_uri", registration.redirect_uri()),
        ("scope", "openid"),
        ("state", state),
        ("nonce", nonce),
        ("code_challenge", &challenge(verifier)),
        ("code_challenge_method", "S256"),
    ]);
    endpoint
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest::digest(&digest::SHA256, verifier.as_bytes()).as_ref())
}

// ring's HMAC verification supplies the constant-time comparison without using
// its deprecated constant_time module. The public domain key is not a secret.
fn equal_secret(expected: &str, actual: &str) -> bool {
    if expected.len() != actual.len() {
        return false;
    }
    let key = hmac::Key::new(hmac::HMAC_SHA256, b"suzaku-oidc-comparison-v1");
    let tag = hmac::sign(&key, expected.as_bytes());
    hmac::verify(&key, actual.as_bytes(), tag.as_ref()).is_ok()
}

fn string<'a>(object: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    object.get(name).and_then(Value::as_str)
}

fn decode_segment(raw: &str, max: usize) -> Result<Vec<u8>, IdentityError> {
    if raw.is_empty() || raw.len() > max.saturating_mul(4).div_ceil(3) + 4 {
        return Err(IdentityError::InvalidIdToken);
    }
    let decoded = URL_SAFE_NO_PAD
        .decode(raw)
        .map_err(|_| IdentityError::InvalidIdToken)?;
    if decoded.len() > max {
        return Err(IdentityError::InvalidIdToken);
    }
    Ok(decoded)
}

fn verify_id_token(token: &str, raw_jwks: &[u8]) -> Result<Value, IdentityError> {
    if token.len() > 16 * 1024 {
        return Err(IdentityError::InvalidIdToken);
    }
    let parts: Vec<_> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(IdentityError::InvalidIdToken);
    }
    let header = strict_json(&decode_segment(parts[0], 2048)?, 2048)
        .map_err(|_| IdentityError::InvalidIdToken)?;
    let header = header.as_object().ok_or(IdentityError::InvalidIdToken)?;
    if string(header, "alg") != Some("RS256")
        || header
            .keys()
            .any(|key| !matches!(key.as_str(), "alg" | "kid" | "typ"))
        || header
            .get("typ")
            .is_some_and(|value| value.as_str() != Some("JWT"))
    {
        return Err(IdentityError::InvalidIdToken);
    }
    let kid = string(header, "kid")
        .filter(|kid| visible(kid, 128))
        .ok_or(IdentityError::InvalidIdToken)?;
    let jwks =
        strict_json(raw_jwks, MAX_JWKS_BODY).map_err(|_| IdentityError::InvalidSigningKeys)?;
    let keys = jwks
        .get("keys")
        .and_then(Value::as_array)
        .filter(|keys| !keys.is_empty() && keys.len() <= 16)
        .ok_or(IdentityError::InvalidSigningKeys)?;
    let mut matches = keys
        .iter()
        .filter(|key| key.get("kid").and_then(Value::as_str) == Some(kid));
    let key = matches
        .next()
        .and_then(Value::as_object)
        .ok_or(IdentityError::InvalidSigningKeys)?;
    if matches.next().is_some()
        || string(key, "kty") != Some("RSA")
        || key
            .get("alg")
            .is_some_and(|value| value.as_str() != Some("RS256"))
        || key
            .get("use")
            .is_some_and(|value| value.as_str() != Some("sig"))
        || key.get("key_ops").is_some_and(|value| {
            value
                .as_array()
                .is_none_or(|ops| ops.len() != 1 || ops[0].as_str() != Some("verify"))
        })
        || ["d", "p", "q", "dp", "dq", "qi", "oth"]
            .iter()
            .any(|name| key.contains_key(*name))
    {
        return Err(IdentityError::InvalidSigningKeys);
    }
    let n = decode_segment(
        string(key, "n").ok_or(IdentityError::InvalidSigningKeys)?,
        1024,
    )
    .map_err(|_| IdentityError::InvalidSigningKeys)?;
    let e = decode_segment(
        string(key, "e").ok_or(IdentityError::InvalidSigningKeys)?,
        8,
    )
    .map_err(|_| IdentityError::InvalidSigningKeys)?;
    if n.len() < 256 || n.first() == Some(&0) || e.is_empty() || e.first() == Some(&0) {
        return Err(IdentityError::InvalidSigningKeys);
    }
    let signature = decode_segment(parts[2], 1024)?;
    let signed_length = parts[0].len() + 1 + parts[1].len();
    RsaPublicKeyComponents { n: &n, e: &e }
        .verify(
            &RSA_PKCS1_2048_8192_SHA256,
            &token.as_bytes()[..signed_length],
            &signature,
        )
        .map_err(|_| IdentityError::InvalidIdToken)?;
    strict_json(&decode_segment(parts[1], 8192)?, 8192).map_err(|_| IdentityError::InvalidIdToken)
}

fn validate_claims(
    claims: &Value,
    registration: &Registration,
    nonce: &str,
    access: &str,
    code: &str,
    now: u64,
) -> Result<(String, u64), IdentityError> {
    let claims = claims.as_object().ok_or(IdentityError::InvalidIdToken)?;
    let subject = string(claims, "sub")
        .filter(|value| visible(value, 255))
        .ok_or(IdentityError::InvalidIdToken)?;
    if string(claims, "iss") != Some(registration.issuer())
        || !string(claims, "nonce").is_some_and(|value| equal_secret(nonce, value))
    {
        return Err(IdentityError::InvalidIdToken);
    }
    let audiences: Vec<&str> = match claims.get("aud") {
        Some(Value::String(audience)) => vec![audience],
        Some(Value::Array(audiences)) if !audiences.is_empty() && audiences.len() <= 8 => audiences
            .iter()
            .map(|value| value.as_str().ok_or(IdentityError::InvalidIdToken))
            .collect::<Result<_, _>>()?,
        _ => return Err(IdentityError::InvalidIdToken),
    };
    if !audiences.contains(&registration.client_id())
        || audiences.iter().any(|audience| !visible(audience, 255))
        || audiences
            .iter()
            .enumerate()
            .any(|(index, audience)| audiences[..index].contains(audience))
        || (audiences.len() > 1 && string(claims, "azp") != Some(registration.client_id()))
        || claims
            .get("azp")
            .is_some_and(|value| value.as_str() != Some(registration.client_id()))
    {
        return Err(IdentityError::InvalidIdToken);
    }
    let issued = claims
        .get("iat")
        .and_then(Value::as_u64)
        .ok_or(IdentityError::InvalidIdToken)?;
    let expires = claims
        .get("exp")
        .and_then(Value::as_u64)
        .ok_or(IdentityError::InvalidIdToken)?;
    if expires <= now
        || expires < issued
        || expires - issued > MAX_SESSION_SECONDS
        || issued > now.saturating_add(30)
        || claims.get("nbf").is_some_and(|value| {
            value.as_u64().is_none_or(|not_before| {
                not_before > now.saturating_add(30) || not_before > expires
            })
        })
    {
        return Err(IdentityError::InvalidIdToken);
    }
    for (name, source) in [("at_hash", access), ("c_hash", code)] {
        if let Some(value) = claims.get(name) {
            let digest = digest::digest(&digest::SHA256, source.as_bytes());
            let expected = URL_SAFE_NO_PAD.encode(&digest.as_ref()[..16]);
            if !value
                .as_str()
                .is_some_and(|value| equal_secret(&expected, value))
            {
                return Err(IdentityError::InvalidIdToken);
            }
        }
    }
    Ok((subject.into(), expires - now))
}

// Reject duplicate keys recursively before projecting any security-critical field.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct UniqueVisitor;
        impl<'de> Visitor<'de> for UniqueVisitor {
            type Value = Unique;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("bounded JSON without duplicate keys")
            }
            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Unique, E> {
                serde_json::Number::from_f64(value)
                    .map(|value| Unique(Value::Number(value)))
                    .ok_or_else(|| E::custom("invalid number"))
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_string<E: de::Error>(self, value: String) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                let mut values = Vec::new();
                while let Some(Unique(value)) = seq.next_element()? {
                    values.push(value);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                let mut values = Map::new();
                while let Some((key, Unique(value))) = map.next_entry::<String, Unique>()? {
                    if values.insert(key, value).is_some() {
                        return Err(de::Error::custom("duplicate key"));
                    }
                }
                Ok(Unique(Value::Object(values)))
            }
        }
        deserializer.deserialize_any(UniqueVisitor)
    }
}
fn strict_json(raw: &[u8], limit: usize) -> Result<Value, ()> {
    if raw.len() > limit {
        return Err(());
    }
    serde_json::from_slice::<Unique>(raw)
        .map(|value| value.0)
        .map_err(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn registration() -> Registration {
        Registration::registered(
            "https://id.example:3443",
            "synthetic_suzaku_client",
            CALLBACK_URI,
        )
        .unwrap()
    }
    fn grant() -> AuthorizationGrant {
        AuthorizationGrant {
            registration: registration(),
            nonce: Secret("synthetic_nonce".into()),
            verifier: Secret("synthetic_verifier".into()),
            code: Secret("synthetic_code".into()),
            received_at: Instant::now(),
            deadline: Instant::now() + Duration::from_secs(30),
        }
    }
    fn claims() -> Value {
        json!({"iss":"https://id.example:3443","sub":"synthetic_subject","aud":"synthetic_suzaku_client","nonce":"synthetic_nonce","iat":1000,"exp":1900})
    }
    fn check_claims(value: &Value) -> Result<(String, u64), IdentityError> {
        validate_claims(
            value,
            &registration(),
            "synthetic_nonce",
            "synthetic_access",
            "synthetic_code",
            1100,
        )
    }

    #[test]
    fn registration_is_explicit_fixed_and_does_not_default_to_another_app() {
        assert!(matches!(
            PendingLogin::begin(
                None,
                "https://id.example:3443/authorize",
                Duration::from_secs(1)
            ),
            Err(IdentityError::MissingRegistration)
        ));
        for (issuer, client, redirect) in [
            ("http://id.example", "client", CALLBACK_URI),
            ("https://id.example/path", "client", CALLBACK_URI),
            ("https://id.example/", "client", CALLBACK_URI),
            ("https://ID.example", "client", CALLBACK_URI),
            ("https://id.example", "", CALLBACK_URI),
            (
                "https://id.example",
                "client",
                "http://127.0.0.1:43817/oidc/callback",
            ),
            (
                "https://id.example",
                "client",
                "http://127.0.0.1:0/oidc/callback",
            ),
        ] {
            assert!(Registration::registered(issuer, client, redirect).is_err());
        }
        assert!(same_origin_endpoint(&registration(), "https://other.example/authorize").is_err());
        assert!(
            same_origin_endpoint(
                &registration(),
                "https://id.example:3443/authorize?client_secret=forbidden"
            )
            .is_err()
        );
    }

    #[test]
    fn absolute_login_deadline_requires_registration_and_an_unexpired_bounded_budget() {
        assert!(matches!(
            PendingLogin::begin_until(None, "https://id.example:3443/authorize", Instant::now()),
            Err(IdentityError::MissingRegistration)
        ));
        for deadline in [Instant::now(), Instant::now() + Duration::from_secs(301)] {
            assert!(matches!(
                PendingLogin::begin_until(
                    Some(registration()),
                    "https://id.example:3443/authorize",
                    deadline,
                ),
                Err(IdentityError::InvalidDeadline)
            ));
        }
    }

    #[test]
    fn pkce_matches_the_standard_s256_vector_and_url_contains_no_verifier() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            challenge(verifier),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let url = authorization_url(
            reqwest::Url::parse("https://id.example:3443/authorize").unwrap(),
            &registration(),
            "synthetic_state",
            "synthetic_nonce",
            verifier,
        );
        let fields: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(fields.get("scope").unwrap(), "openid");
        assert_eq!(fields.get("code_challenge_method").unwrap(), "S256");
        assert_eq!(fields.get("redirect_uri").unwrap(), CALLBACK_URI);
        for forbidden in [
            "client_secret",
            "resource",
            "audience",
            "refresh_token",
            "code_verifier",
        ] {
            assert!(!fields.contains_key(forbidden));
        }
        assert!(!url.as_str().contains(verifier));
        let state = random_secret().unwrap();
        let nonce = random_secret().unwrap();
        let verifier = random_secret().unwrap();
        assert_eq!(
            (state.0.len(), nonce.0.len(), verifier.0.len()),
            (43, 43, 43)
        );
        assert_ne!(state.0, nonce.0);
        assert_ne!(nonce.0, verifier.0);
    }

    #[test]
    fn code_exchange_is_only_the_public_client_form_and_expires() {
        let mut grant = grant();
        let form = grant.token_form().unwrap();
        assert_eq!(form.len(), 5);
        assert_eq!(form[0], ("grant_type", "authorization_code"));
        assert_eq!(form[1], ("client_id", "synthetic_suzaku_client"));
        assert!(
            !form
                .iter()
                .any(|(key, _)| key.contains("secret") || key.contains("refresh"))
        );
        grant.deadline = Instant::now();
        assert_eq!(grant.token_form(), Err(IdentityError::Expired));
    }

    #[test]
    fn claim_validation_requires_identity_transaction_audience_and_hard_expiry() {
        assert_eq!(
            check_claims(&claims()),
            Ok(("synthetic_subject".into(), 800))
        );
        for (name, value) in [
            ("iss", json!("https://evil.example")),
            ("sub", json!("")),
            ("aud", json!("some_other_app")),
            ("nonce", json!("wrong")),
            ("iat", json!(1131)),
            ("exp", json!(1100)),
            ("exp", json!(1901)),
            ("nbf", json!(1131)),
            ("azp", json!("other_client")),
            ("at_hash", json!("wrong")),
            ("c_hash", json!("wrong")),
        ] {
            let mut input = claims();
            input[name] = value;
            assert!(
                check_claims(&input).is_err(),
                "claim {name} must be rejected"
            );
        }
        for name in ["iss", "sub", "aud", "nonce", "iat", "exp"] {
            let mut input = claims();
            input.as_object_mut().unwrap().remove(name);
            assert!(check_claims(&input).is_err(), "missing claim {name}");
        }
        let mut input = claims();
        input["aud"] = json!(["synthetic_suzaku_client", "another_audience"]);
        assert!(check_claims(&input).is_err());
        input["azp"] = json!("synthetic_suzaku_client");
        assert!(check_claims(&input).is_ok());
        let mut duplicate = input.clone();
        duplicate["aud"] = json!(["synthetic_suzaku_client", "synthetic_suzaku_client"]);
        assert!(check_claims(&duplicate).is_err());
        for (field, original) in [
            ("at_hash", "synthetic_access"),
            ("c_hash", "synthetic_code"),
        ] {
            let hash = digest::digest(&digest::SHA256, original.as_bytes());
            input[field] = json!(URL_SAFE_NO_PAD.encode(&hash.as_ref()[..16]));
        }
        assert!(check_claims(&input).is_ok());
    }

    #[test]
    fn malformed_token_responses_and_duplicate_security_keys_fail_closed() {
        for input in [br#"{"access_token":"a","access_token":"b"}"#.as_slice(), br#"{"refresh_token":"unexpected"}"#, br#"{"access_token":"synthetic","id_token":"invalid","token_type":"Bearer","expires_in":901}"#, br#"{"access_token":"synthetic","id_token":"invalid","token_type":"Bearer","expires_in":900,"scope":"openid email"}"#] {
            assert!(grant().verify_token_response(input, b"{}", UNIX_EPOCH + Duration::from_secs(1100), Instant::now()).is_err());
        }
        assert!(strict_json(br#"{"nested":{"kid":"a","kid":"b"}}"#, 1024).is_err());
        assert!(strict_json(&vec![b' '; MAX_TOKEN_BODY + 1], MAX_TOKEN_BODY).is_err());
        let identical = br#"{"access_token":"synthetic_id_token","id_token":"synthetic_id_token","token_type":"Bearer","expires_in":900}"#;
        assert!(matches!(
            grant().verify_token_response(
                identical,
                b"{}",
                UNIX_EPOCH + Duration::from_secs(1100),
                Instant::now()
            ),
            Err(IdentityError::InvalidTokenResponse)
        ));
    }

    #[test]
    fn expired_memory_session_cannot_release_its_access_token() {
        let mut session = VerifiedSession {
            issuer: "https://id.example".into(),
            subject: "synthetic_subject".into(),
            access_token: Secret("synthetic_access".into()),
            valid_until: Instant::now() + Duration::from_secs(1),
        };
        assert_eq!(session.with_access_token(str::len), Ok(16));
        session.valid_until = Instant::now();
        let mut called = false;
        assert_eq!(
            session.with_access_token(|_| {
                called = true;
            }),
            Err(IdentityError::Expired)
        );
        assert!(!called);
    }

    #[test]
    fn fractional_wall_clock_never_extends_the_id_token_expiry() {
        assert_eq!(
            id_remaining_duration(1900, Duration::new(1100, 900_000_000)),
            Ok(Duration::new(799, 100_000_000))
        );
        assert_eq!(
            id_remaining_duration(1900, Duration::from_secs(1900)),
            Err(IdentityError::Expired)
        );
        assert_eq!(
            id_remaining_duration(1900, Duration::new(1900, 1)),
            Err(IdentityError::Expired)
        );
    }

    #[test]
    fn publication_rechecks_transaction_and_session_after_verification_work() {
        let start = Instant::now();
        let transaction = start + Duration::from_secs(1);
        let session = start + Duration::from_secs(900);
        assert_eq!(
            check_session_publication(transaction, session, start),
            Ok(())
        );
        assert_eq!(
            check_session_publication(transaction, session, transaction),
            Err(IdentityError::Expired)
        );
        assert_eq!(
            check_session_publication(session, transaction, transaction),
            Err(IdentityError::Expired)
        );
        assert_eq!(
            check_session_publication(transaction, session, transaction + Duration::from_nanos(1)),
            Err(IdentityError::Expired)
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn synthetic_rs256_signature_is_required_before_publishing_any_session() {
        use std::{
            fs,
            io::Write,
            os::unix::fs::PermissionsExt,
            process::{Command, Stdio},
        };
        struct Temporary(std::path::PathBuf);
        impl Drop for Temporary {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let suffix = random_secret().unwrap();
        let directory = std::env::temp_dir().join(format!("suzaku-oidc-rsa-{}", suffix.0));
        fs::create_dir(&directory).unwrap();
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).unwrap();
        let temporary = Temporary(directory);
        let key = temporary.0.join("synthetic-private.pem");
        // This generated private key is synthetic, lives only in a private tmp
        // fixture and is never committed, logged, or used by a real issuer.
        let output = Command::new("openssl")
            .args([
                "genpkey",
                "-algorithm",
                "RSA",
                "-pkeyopt",
                "rsa_keygen_bits:2048",
                "-out",
            ])
            .arg(&key)
            .output()
            .unwrap();
        assert!(output.status.success(), "synthetic RSA generation failed");
        let output = Command::new("openssl")
            .args(["rsa", "-noout", "-modulus", "-in"])
            .arg(&key)
            .output()
            .unwrap();
        assert!(output.status.success());
        let hexadecimal = std::str::from_utf8(&output.stdout)
            .unwrap()
            .trim()
            .strip_prefix("Modulus=")
            .unwrap();
        let modulus: Vec<u8> = hexadecimal
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let jwk = json!({"kty":"RSA","kid":"synthetic-key","alg":"RS256","use":"sig","n":URL_SAFE_NO_PAD.encode(modulus),"e":"AQAB"});
        let jwks = serde_json::to_vec(&json!({"keys":[jwk.clone()]})).unwrap();
        let now = SystemTime::now();
        let unix_now = now.duration_since(UNIX_EPOCH).unwrap().as_secs();
        let mut value = claims();
        value["iat"] = json!(unix_now);
        value["exp"] = json!(unix_now + 900);
        let header =
            URL_SAFE_NO_PAD.encode(br#"{"alg":"RS256","kid":"synthetic-key","typ":"JWT"}"#);
        let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&value).unwrap());
        let signed = format!("{header}.{payload}");
        let mut signer = Command::new("openssl")
            .args(["dgst", "-sha256", "-sign"])
            .arg(&key)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        signer
            .stdin
            .take()
            .unwrap()
            .write_all(signed.as_bytes())
            .unwrap();
        let output = signer.wait_with_output().unwrap();
        assert!(output.status.success());
        let token = format!("{signed}.{}", URL_SAFE_NO_PAD.encode(&output.stdout));
        let response = |token: &str| {
            serde_json::to_vec(&json!({"access_token":"synthetic_access","id_token":token,"token_type":"Bearer","expires_in":900,"scope":"openid"})).unwrap()
        };
        let session = grant()
            .verify_token_response(&response(&token), &jwks, now, Instant::now())
            .unwrap();
        assert_eq!(session.issuer(), "https://id.example:3443");
        assert_eq!(session.subject(), "synthetic_subject");
        assert_eq!(session.with_access_token(str::len), Ok(16));
        let mut signature = output.stdout;
        signature[0] ^= 1;
        let tampered = format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature));
        assert!(
            grant()
                .verify_token_response(&response(&tampered), &jwks, now, Instant::now())
                .is_err()
        );
        let ambiguous = serde_json::to_vec(&json!({"keys":[jwk.clone(),jwk]})).unwrap();
        assert!(
            grant()
                .verify_token_response(&response(&token), &ambiguous, now, Instant::now())
                .is_err()
        );
        let injected = format!(
            "{}.{}.{}",
            URL_SAFE_NO_PAD
                .encode(br#"{"alg":"RS256","kid":"synthetic-key","jku":"https://evil.example"}"#),
            payload,
            token.rsplit('.').next().unwrap()
        );
        assert!(
            grant()
                .verify_token_response(&response(&injected), &jwks, now, Instant::now())
                .is_err()
        );
    }
}
