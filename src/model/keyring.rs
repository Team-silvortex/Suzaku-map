//! Linux desktop Secret Service. Public callers can manage an endpoint-bound
//! reference, but only the model transport can consume a stored credential.
use super::{
    ModelCredentialStatus,
    pairing::{Invitation, PairError, PendingImport},
    transport,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::digest::{SHA256, digest};
use secret_service::{Collection, EncryptionType, Item, SecretService};
use std::{collections::HashMap, future::Future, time::Duration};
use zeroize::Zeroizing;

pub fn valid_slot(slot: &str) -> bool {
    (1..=32).contains(&slot.len())
        && slot.as_bytes()[0].is_ascii_lowercase()
        && slot
            .bytes()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == b'_')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyringError {
    Invalid,
    Unavailable,
    Locked,
    Missing,
    Ambiguous,
    Unconfirmed,
    Imported,
    Occupied,
    Pair(PairError),
}

impl From<secret_service::Error> for KeyringError {
    fn from(error: secret_service::Error) -> Self {
        if matches!(error, secret_service::Error::Locked) {
            Self::Locked
        } else {
            Self::Unavailable
        }
    }
}

/// Public metadata only. Keep the full target out of plaintext keyring attributes.
pub struct KeyringSlot {
    name: String,
    endpoint: String,
    recipient: String,
}

struct Record {
    imported: bool,
    key: Zeroizing<Vec<u8>>,
}

impl KeyringSlot {
    pub fn new(endpoint: &str, name: &str) -> Result<Self, KeyringError> {
        if !valid_slot(name) || !transport::is_cloud_endpoint(endpoint) {
            return Err(KeyringError::Invalid);
        }
        Ok(Self {
            name: name.to_owned(),
            endpoint: endpoint.to_owned(),
            recipient: URL_SAFE_NO_PAD.encode(digest(&SHA256, endpoint.as_bytes())),
        })
    }

    fn attributes(&self) -> HashMap<&str, &str> {
        HashMap::from([
            ("application", "dev.suzaku.map"),
            ("purpose", "model-api-v1"),
            ("slot", self.name.as_str()),
            ("endpoint-sha256", self.recipient.as_str()),
        ])
    }

    async fn find<'a>(
        &self,
        collection: &'a Collection<'_>,
    ) -> Result<Option<Item<'a>>, KeyringError> {
        collection.ensure_unlocked().await?;
        let mut items = collection.search_items(self.attributes()).await?;
        match items.len() {
            0 => Ok(None),
            1 => {
                let item = items.pop().unwrap();
                item.ensure_unlocked().await?;
                Ok(Some(item))
            }
            _ => Err(KeyringError::Ambiguous),
        }
    }

    fn encode(&self, key: &[u8], imported: bool) -> Zeroizing<Vec<u8>> {
        let mut buf = Zeroizing::new(Vec::with_capacity(2 + self.recipient.len() + key.len()));
        buf.extend_from_slice(&[1, u8::from(imported)]);
        buf.extend_from_slice(self.recipient.as_bytes());
        buf.extend_from_slice(key);
        buf
    }

    fn decode(&self, value: &[u8]) -> Result<Record, KeyringError> {
        let [1, origin @ 0..=1, rest @ ..] = value else {
            return Err(KeyringError::Invalid);
        };
        let key = rest
            .strip_prefix(self.recipient.as_bytes())
            .ok_or(KeyringError::Invalid)?;
        validate(key)?;
        Ok(Record {
            imported: *origin == 1,
            key: Zeroizing::new(key.to_vec()),
        })
    }

    async fn read(&self, collection: &Collection<'_>) -> Result<Record, KeyringError> {
        let item = self.find(collection).await?.ok_or(KeyringError::Missing)?;
        self.decode(&Zeroizing::new(item.get_secret().await?))
    }

    async fn record(&self) -> Result<Record, KeyringError> {
        let service = SecretService::connect(EncryptionType::Dh).await?;
        let collection = persistent_collection(&service).await?;
        self.read(&collection).await
    }

    pub(super) async fn load(&self) -> Result<Zeroizing<Vec<u8>>, KeyringError> {
        self.record().await.map(|record| record.key)
    }

    /// Only provision an owner-entered credential, after the sharing warning.
    pub fn seal_for(&self, invitation: &Invitation) -> Result<String, KeyringError> {
        invitation
            .check_target(&self.endpoint)
            .map_err(KeyringError::Pair)?;
        let record = manage(self.record())?;
        if record.imported {
            return Err(KeyringError::Imported);
        }
        invitation
            .seal(&self.endpoint, &record.key)
            .map_err(KeyringError::Pair)
    }

    /// Never replace an existing desktop slot on a scan.
    pub fn import(name: &str, pending: PendingImport) -> Result<(), KeyringError> {
        let slot = Self::new(pending.endpoint(), name)?;
        slot.write(&pending.accept().map_err(KeyringError::Pair)?, true)
    }

    /// Explicit, bounded CLI checks. No browser, unlock request or model call.
    pub fn status(&self) -> ModelCredentialStatus {
        match manage(self.load()) {
            Ok(_) => ModelCredentialStatus::Present,
            Err(KeyringError::Missing) => ModelCredentialStatus::Missing,
            Err(KeyringError::Invalid) => ModelCredentialStatus::Invalid,
            Err(KeyringError::Locked) => ModelCredentialStatus::Locked,
            Err(_) => ModelCredentialStatus::Unavailable,
        }
    }

    /// Upsert one exact entry and confirm it by reading it back.
    pub fn set(&self, key: &[u8]) -> Result<(), KeyringError> {
        self.write(key, false)
    }

    fn write(&self, key: &[u8], imported: bool) -> Result<(), KeyringError> {
        validate(key)?;
        let encoded = self.encode(key, imported);
        manage(async {
            let service = SecretService::connect(EncryptionType::Dh).await?;
            let collection = persistent_collection(&service).await?;
            if let Some(item) = self.find(&collection).await? {
                if imported {
                    return Err(KeyringError::Occupied);
                }
                item.set_secret(&encoded, "application/octet-stream")
                    .await?;
            } else {
                collection
                    .create_item(
                        &format!("Suzaku Map · model · {}", self.name),
                        self.attributes(),
                        &encoded,
                        false,
                        "application/octet-stream",
                    )
                    .await?;
            }
            let record = self.read(&collection).await?;
            if record.key.as_slice() != key || record.imported != imported {
                return Err(KeyringError::Unconfirmed);
            }
            Ok(())
        })
    }

    pub fn clear(&self) -> Result<(), KeyringError> {
        manage(async {
            let service = SecretService::connect(EncryptionType::Dh).await?;
            let collection = persistent_collection(&service).await?;
            if let Some(item) = self.find(&collection).await? {
                item.delete().await?;
                if self.find(&collection).await?.is_some() {
                    return Err(KeyringError::Unconfirmed);
                }
            }
            Ok(())
        })
    }
}

fn validate(bytes: &[u8]) -> Result<(), KeyringError> {
    std::str::from_utf8(bytes)
        .ok()
        .filter(|s| transport::valid_api_key(s))
        .map(|_| ())
        .ok_or(KeyringError::Invalid)
}

async fn persistent_collection<'a>(
    service: &'a SecretService<'_>,
) -> Result<Collection<'a>, KeyringError> {
    let collection = service.get_default_collection().await?;
    if collection.collection_path.as_str() == "/org/freedesktop/secrets/collection/session" {
        return Err(KeyringError::Unavailable);
    }
    Ok(collection)
}

fn manage<T>(work: impl Future<Output = Result<T, KeyringError>>) -> Result<T, KeyringError> {
    // Blocking management runs outside async workers. Model requests use load()
    // directly under their own cancellation and end-to-end deadline.
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(KeyringError::Unavailable);
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| KeyringError::Unavailable)?;
    let result =
        runtime.block_on(async { tokio::time::timeout(Duration::from_secs(5), work).await });
    runtime.shutdown_background();
    result.unwrap_or(Err(KeyringError::Unconfirmed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_are_namespaced_and_bound_to_the_complete_https_target() {
        let endpoint = "https://example.invalid/v1/chat/completions";
        for slot in [
            "",
            ".bad",
            "0",
            "A",
            "a:b",
            "sk-example",
            "a b",
            &"a".repeat(33),
        ] {
            assert!(KeyringSlot::new(endpoint, slot).is_err());
        }
        assert!(KeyringSlot::new("http://127.0.0.1:1/query", "home").is_err());
        let slot = KeyringSlot::new(endpoint, "work_2").unwrap();
        let changed = KeyringSlot::new(&format!("{endpoint}/x"), "work_2").unwrap();
        assert_ne!(slot.attributes(), changed.attributes());
        assert!(slot.attributes().values().all(|v| !v.contains("example")));
        for bytes in [
            b"".as_slice(),
            b"two words",
            b"a\n",
            b"a\0",
            &[0xfe],
            &[b'a'; 8193],
        ] {
            assert_eq!(slot.set(bytes), Err(KeyringError::Invalid));
        }
    }
}
