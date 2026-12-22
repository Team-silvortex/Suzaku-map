//! In-person provisioning for distributable, user-controlled API credentials.
//! No URLs to follow, private keys on disk, network requests or cloud consent.
//! HPKE base mode needs an authenticated out-of-band check of BOTH screens.
use super::transport;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as BASE64};
use hpke::{
    Deserializable, Kem, OpModeR, OpModeS, Serializable, aead::ChaCha20Poly1305, kdf::HkdfSha256,
    kem::X25519HkdfSha256, single_shot_open, single_shot_seal,
};
use ring::digest::{SHA256, digest};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

pub mod qr;

type Suite = X25519HkdfSha256;
const INFO: &[u8] = b"Suzaku Map / offline model credential / 1";
const INVITE: &str = "suzaku-pair:1:";
const RESPONSE: &str = "suzaku-sealed:1:";
pub const TTL: Duration = Duration::from_secs(180);
// Bound optical density for small phone screens. Never split or truncate secrets.
const MAX_PAYLOAD: usize = 1024;
const MAX_QR: usize = 1450;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairError {
    Invalid,
    Expired,
    Restricted,
    TooLarge,
    Unavailable,
}

fn now() -> Result<u64, PairError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .map_err(|_| PairError::Expired)
}

fn check_expiry(expires: u64) -> Result<(), PairError> {
    let current = now()?;
    if current >= expires || expires - current > TTL.as_secs() + 30 {
        return Err(PairError::Expired);
    }
    Ok(())
}

/// Short comparison value, never a substitute for the encrypted response.
pub fn fingerprint(frame: &str) -> String {
    let sum = digest(&SHA256, frame.as_bytes());
    let b = sum.as_ref();
    format!(
        "{:02X}{:02X} {:02X}{:02X} {:02X}{:02X}",
        b[0], b[1], b[2], b[3], b[4], b[5]
    )
}

pub fn check_target(endpoint: &str) -> Result<(), PairError> {
    if !transport::is_cloud_endpoint(endpoint)
        || !endpoint.starts_with("https://")
        || !endpoint.is_ascii()
        || endpoint.contains('%')
    {
        return Err(PairError::Invalid);
    }
    let url = reqwest::Url::parse(endpoint).map_err(|_| PairError::Invalid)?;
    let host = url
        .host_str()
        .ok_or(PairError::Invalid)?
        .trim_end_matches('.');
    // The official services prohibit sharing API keys with other users.
    // A model name alone says nothing about the operator of a deployment.
    if ["openai.com", "deepseek.com"].iter().any(|domain| {
        host == *domain
            || host
                .strip_suffix(domain)
                .is_some_and(|prefix| prefix.ends_with('.'))
    }) {
        return Err(PairError::Restricted);
    }
    let (authority, path) = endpoint[8..].split_once('/').ok_or(PairError::Invalid)?;
    if authority.is_empty()
        || authority.ends_with(':')
        || path.contains("//")
        || path.starts_with('/')
        || path.split('/').any(|s| matches!(s, "." | ".."))
    {
        return Err(PairError::Invalid);
    }
    Ok(())
}

pub struct Invitation {
    frame: String,
    expires: u64,
    public: <Suite as Kem>::PublicKey,
}

impl Invitation {
    /// Validate type, format and lifetime before prompting or accessing storage.
    pub fn parse(frame: &str) -> Result<Self, PairError> {
        let encoded = frame
            .strip_prefix(INVITE)
            .filter(|s| s.len() == 54)
            .ok_or(PairError::Invalid)?;
        let bytes = BASE64.decode(encoded).map_err(|_| PairError::Invalid)?;
        let expires = u64::from_be_bytes(bytes[..8].try_into().map_err(|_| PairError::Invalid)?);
        check_expiry(expires)?;
        let public =
            <Suite as Kem>::PublicKey::from_bytes(&bytes[8..]).map_err(|_| PairError::Invalid)?;
        Ok(Self {
            frame: frame.to_owned(),
            expires,
            public,
        })
    }

    pub fn frame(&self) -> &str {
        &self.frame
    }
    pub fn expires(&self) -> u64 {
        self.expires
    }

    pub fn check_target(&self, endpoint: &str) -> Result<(), PairError> {
        check_expiry(self.expires)?;
        check_target(endpoint)
    }

    /// The caller has confirmed that the two invitation fingerprints match and
    /// that the owner is allowed to provision this credential on another device.
    pub(crate) fn seal(&self, endpoint: &str, token: &[u8]) -> Result<String, PairError> {
        self.check_target(endpoint)?;
        if !std::str::from_utf8(token).is_ok_and(transport::valid_api_key) {
            return Err(PairError::Invalid);
        }
        let length = endpoint.len() + 1 + token.len();
        if length > MAX_PAYLOAD {
            return Err(PairError::TooLarge);
        }
        let mut payload = Zeroizing::new(Vec::with_capacity(length));
        payload.extend_from_slice(endpoint.as_bytes());
        payload.push(0);
        payload.extend_from_slice(token);
        let (enc, ciphertext) = std::panic::catch_unwind(|| {
            single_shot_seal::<ChaCha20Poly1305, HkdfSha256, Suite>(
                &OpModeS::Base,
                &self.public,
                INFO,
                &payload,
                self.frame.as_bytes(),
            )
        })
        .map_err(|_| PairError::Unavailable)?
        .map_err(|_| PairError::Invalid)?;
        let mut bytes = enc.to_bytes().to_vec();
        bytes.extend_from_slice(&ciphertext);
        check_expiry(self.expires)?;
        Ok(format!("{RESPONSE}{}", BASE64.encode(bytes)))
    }
}

/// Exists only while the receiver is on the pairing screen. Consumed on the
/// first response, including a malformed or mismatched response.
pub struct Receiver {
    private: <Suite as Kem>::PrivateKey,
    invitation: Invitation,
    started: Instant,
}

impl Receiver {
    pub fn begin() -> Result<Self, PairError> {
        let (private, public) =
            std::panic::catch_unwind(Suite::gen_keypair).map_err(|_| PairError::Unavailable)?;
        let expires = now()?
            .checked_add(TTL.as_secs())
            .ok_or(PairError::Expired)?;
        let mut payload = expires.to_be_bytes().to_vec();
        payload.extend_from_slice(&public.to_bytes());
        let frame = format!("{INVITE}{}", BASE64.encode(payload));
        Ok(Self {
            private,
            invitation: Invitation {
                frame,
                expires,
                public,
            },
            started: Instant::now(),
        })
    }

    pub fn invitation(&self) -> &Invitation {
        &self.invitation
    }

    pub fn review(self, response: &str) -> Result<PendingImport, PairError> {
        check_expiry(self.invitation.expires)?;
        if self.started.elapsed() >= TTL {
            return Err(PairError::Expired);
        }
        let encoded = response
            .strip_prefix(RESPONSE)
            .filter(|_| response.len() <= MAX_QR)
            .ok_or(PairError::Invalid)?;
        let bytes = BASE64.decode(encoded).map_err(|_| PairError::Invalid)?;
        if !(49..=48 + MAX_PAYLOAD).contains(&bytes.len()) {
            return Err(PairError::Invalid);
        }
        let enc = <Suite as Kem>::EncappedKey::from_bytes(&bytes[..32])
            .map_err(|_| PairError::Invalid)?;
        let payload = Zeroizing::new(
            single_shot_open::<ChaCha20Poly1305, HkdfSha256, Suite>(
                &OpModeR::Base,
                &self.private,
                &enc,
                INFO,
                &bytes[32..],
                self.invitation.frame.as_bytes(),
            )
            .map_err(|_| PairError::Invalid)?,
        );
        let n = payload
            .iter()
            .position(|b| *b == 0)
            .ok_or(PairError::Invalid)?;
        let endpoint = std::str::from_utf8(&payload[..n])
            .map_err(|_| PairError::Invalid)?
            .to_owned();
        check_target(&endpoint)?;
        let token = Zeroizing::new(payload[n + 1..].to_vec());
        if !std::str::from_utf8(&token).is_ok_and(transport::valid_api_key) {
            return Err(PairError::Invalid);
        }
        Ok(PendingImport {
            endpoint,
            token,
            started: self.started,
            expires: self.invitation.expires,
        })
    }
}

/// The caller can display the exact target before consent. No general key getter.
pub struct PendingImport {
    endpoint: String,
    token: Zeroizing<Vec<u8>>,
    started: Instant,
    expires: u64,
}

impl PendingImport {
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
    pub(crate) fn accept(self) -> Result<Zeroizing<Vec<u8>>, PairError> {
        check_expiry(self.expires)?;
        if self.started.elapsed() >= TTL {
            return Err(PairError::Expired);
        }
        Ok(self.token)
    }
}

#[cfg(test)]
mod tests;
