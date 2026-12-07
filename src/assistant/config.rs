//! Assistant-owned settings. Sharing a model identity never shares permission.

use serde_json::{Map, Value, json};

use super::AssistantError;
use crate::model::{ModelConnection, ModelScope};

const CONFIG_FORMAT: u64 = 1;
const MAX_CONFIG_BYTES: usize = 16 * 1024;

/// Request limits for the explicit assistant, independent of IME prediction.
#[derive(Clone, PartialEq, Eq)]
pub struct AssistantPolicy {
    pub timeout_ms: u64,
    pub max_tokens: u32,
    pub temperature_tenths: u32,
}

impl Default for AssistantPolicy {
    fn default() -> Self {
        Self {
            timeout_ms: 30_000,
            max_tokens: 1024,
            temperature_tenths: 4,
        }
    }
}

impl AssistantPolicy {
    pub fn validate(&self) -> Result<(), AssistantError> {
        if !(100..=60_000).contains(&self.timeout_ms)
            || !(1..=4096).contains(&self.max_tokens)
            || self.temperature_tenths > 20
        {
            return Err(AssistantError::InvalidConfiguration);
        }
        Ok(())
    }

    fn to_json(&self) -> Value {
        json!({
            "timeout_ms": self.timeout_ms,
            "max_tokens": self.max_tokens,
            "temperature_tenths": self.temperature_tenths,
        })
    }

    fn from_json(value: &Value) -> Result<Self, AssistantError> {
        let fields = exact_object(value, &["timeout_ms", "max_tokens", "temperature_tenths"])?;
        let policy = Self {
            timeout_ms: unsigned(&fields["timeout_ms"])?,
            max_tokens: u32::try_from(unsigned(&fields["max_tokens"])?)
                .map_err(|_| AssistantError::InvalidConfiguration)?,
            temperature_tenths: u32::try_from(unsigned(&fields["temperature_tenths"])?)
                .map_err(|_| AssistantError::InvalidConfiguration)?,
        };
        policy.validate()?;
        Ok(policy)
    }
}

/// Explicit assistant configuration. It contains neither prompts nor raw keys.
/// Deliberately no `Debug`: connection details must not leak through diagnostics.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct AssistantConfig {
    pub enabled: bool,
    pub connection: Option<ModelConnection>,
    pub cloud_consent: bool,
    pub policy: AssistantPolicy,
}

impl AssistantConfig {
    /// Validate saved settings without reading credentials or sending a request.
    /// Cloud consent is checked separately at the actual send boundary.
    pub fn validate(&self) -> Result<(), AssistantError> {
        self.policy.validate()?;
        match &self.connection {
            None if self.enabled || self.cloud_consent => Err(AssistantError::InvalidConfiguration),
            None => Ok(()),
            Some(connection) => {
                connection
                    .validate()
                    .map_err(|_| AssistantError::InvalidConfiguration)?;
                if connection.scope == ModelScope::Local && self.cloud_consent {
                    return Err(AssistantError::InvalidConfiguration);
                }
                Ok(())
            }
        }
    }

    /// Replace only the connection identity, revoking consent when it changes.
    /// A rejected replacement leaves every original setting intact.
    pub fn set_connection(
        &mut self,
        connection: Option<ModelConnection>,
    ) -> Result<(), AssistantError> {
        let mut candidate = self.clone();
        if candidate.connection != connection {
            candidate.cloud_consent = false;
        }
        candidate.connection = connection;
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }

    pub fn to_json(&self) -> Value {
        json!({
            "format": CONFIG_FORMAT,
            "enabled": self.enabled,
            "connection": self.connection.as_ref().map(ModelConnection::to_json),
            "cloud_consent": self.cloud_consent,
            "policy": self.policy.to_json(),
        })
    }

    /// Parse bounded, versioned JSON, rejecting unknown and duplicate fields.
    pub fn from_json(raw: &str) -> Result<Self, AssistantError> {
        if raw.len() > MAX_CONFIG_BYTES {
            return Err(AssistantError::InvalidConfiguration);
        }
        let value = crate::strict_json::parse(raw.as_bytes())
            .map_err(|_| AssistantError::InvalidConfiguration)?;
        let fields = exact_object(
            &value,
            &["format", "enabled", "connection", "cloud_consent", "policy"],
        )?;
        if fields["format"].as_u64() != Some(CONFIG_FORMAT) {
            return Err(AssistantError::InvalidConfiguration);
        }
        let config = Self {
            enabled: fields["enabled"]
                .as_bool()
                .ok_or(AssistantError::InvalidConfiguration)?,
            connection: match &fields["connection"] {
                Value::Null => None,
                value => Some(
                    ModelConnection::from_json(value)
                        .map_err(|_| AssistantError::InvalidConfiguration)?,
                ),
            },
            cloud_consent: fields["cloud_consent"]
                .as_bool()
                .ok_or(AssistantError::InvalidConfiguration)?,
            policy: AssistantPolicy::from_json(&fields["policy"])?,
        };
        config.validate()?;
        Ok(config)
    }
}

fn exact_object<'a>(
    value: &'a Value,
    keys: &[&str],
) -> Result<&'a Map<String, Value>, AssistantError> {
    let fields = value
        .as_object()
        .ok_or(AssistantError::InvalidConfiguration)?;
    if fields.len() != keys.len() || keys.iter().any(|key| !fields.contains_key(*key)) {
        return Err(AssistantError::InvalidConfiguration);
    }
    Ok(fields)
}

fn unsigned(value: &Value) -> Result<u64, AssistantError> {
    value.as_u64().ok_or(AssistantError::InvalidConfiguration)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ModelProtocol, ModelProviderConfig};

    fn cloud_connection() -> ModelConnection {
        ModelConnection {
            scope: ModelScope::Cloud,
            protocol: ModelProtocol::ChatCompletions,
            endpoint: "https://models.example/v1/chat/completions".into(),
            model: "assistant-test-model".into(),
            api_key_env: Some("SUZAKU_ASSISTANT_TEST_KEY".into()),
        }
    }

    fn cloud_config() -> AssistantConfig {
        AssistantConfig {
            enabled: true,
            connection: Some(cloud_connection()),
            cloud_consent: true,
            ..Default::default()
        }
    }

    fn rejects(raw: &str) {
        assert!(matches!(
            AssistantConfig::from_json(raw),
            Err(AssistantError::InvalidConfiguration)
        ));
    }

    #[test]
    fn defaults_are_disabled_unconfigured_and_independent() {
        let config = AssistantConfig::default();
        assert!(!config.enabled);
        assert!(config.connection.is_none());
        assert!(!config.cloud_consent);
        assert_eq!(config.policy.timeout_ms, 30_000);
        assert_eq!(config.policy.max_tokens, 1024);
        assert_eq!(config.policy.temperature_tenths, 4);
        assert!(config.validate().is_ok());
        let mut other = config.clone();
        other.policy.timeout_ms = 100;
        assert_eq!(config.policy.timeout_ms, 30_000);
    }

    #[test]
    fn copying_prediction_identity_does_not_copy_permissions_prompts_or_policy() {
        let prediction = ModelProviderConfig {
            scope: ModelScope::Cloud,
            protocol: ModelProtocol::ChatCompletions,
            endpoint: "https://models.example/v1/chat/completions".into(),
            model: "shared-test-model".into(),
            api_key_env: Some("SUZAKU_SHARED_TEST_KEY".into()),
            cloud_consent: true,
            system_prompt: "prediction-only instruction".into(),
            max_tokens: 32,
            temperature_tenths: 1,
            timeout_ms: 1200,
            handwriting_hint: Some("prediction-only hint".into()),
        };
        let mut config = AssistantConfig::default();
        config
            .set_connection(Some(ModelConnection::from(&prediction)))
            .unwrap();
        assert!(config.connection == Some(ModelConnection::from(&prediction)));
        assert!(!config.enabled);
        assert!(!config.cloud_consent);
        assert!(config.policy == AssistantPolicy::default());
        let serialized = config.to_json().to_string();
        assert!(!serialized.contains("prediction-only"));
        assert!(!serialized.contains("system_prompt"));
        assert!(!serialized.contains("handwriting_hint"));
    }

    #[test]
    fn enabled_cloud_without_consent_is_valid_saved_configuration() {
        let mut config = cloud_config();
        config.cloud_consent = false;
        assert!(config.validate().is_ok());
        assert!(AssistantConfig::from_json(&config.to_json().to_string()).is_ok());
    }

    #[test]
    fn missing_connection_requires_disabled_and_no_consent() {
        for (enabled, cloud_consent) in [(true, false), (false, true), (true, true)] {
            let config = AssistantConfig {
                enabled,
                cloud_consent,
                ..Default::default()
            };
            assert!(config.validate().is_err());
            rejects(&config.to_json().to_string());
        }
    }

    #[test]
    fn local_connection_rejects_cloud_consent_even_when_disabled() {
        for enabled in [false, true] {
            let config = AssistantConfig {
                enabled,
                connection: Some(ModelConnection::from(&ModelProviderConfig::default())),
                cloud_consent: true,
                ..Default::default()
            };
            assert!(config.validate().is_err());
            rejects(&config.to_json().to_string());
        }
    }

    #[test]
    fn disabled_config_still_validates_connection_and_policy() {
        for connection in [
            ModelConnection {
                model: String::new(),
                ..cloud_connection()
            },
            ModelConnection {
                endpoint: "http://models.example/v1/chat/completions".into(),
                ..cloud_connection()
            },
            ModelConnection {
                api_key_env: Some("not an environment name".into()),
                ..cloud_connection()
            },
        ] {
            let config = AssistantConfig {
                connection: Some(connection),
                ..Default::default()
            };
            assert!(config.validate().is_err());
            rejects(&config.to_json().to_string());
        }
        let mut config = AssistantConfig::default();
        config.policy.max_tokens = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn policy_accepts_inclusive_bounds_and_rejects_outside_values() {
        for policy in [
            AssistantPolicy {
                timeout_ms: 100,
                max_tokens: 1,
                temperature_tenths: 0,
            },
            AssistantPolicy {
                timeout_ms: 60_000,
                max_tokens: 4096,
                temperature_tenths: 20,
            },
        ] {
            assert!(policy.validate().is_ok());
            let config = AssistantConfig {
                policy,
                ..Default::default()
            };
            assert!(AssistantConfig::from_json(&config.to_json().to_string()).is_ok());
        }
        for (field, value) in [
            ("timeout_ms", 99),
            ("timeout_ms", 60_001),
            ("max_tokens", 0),
            ("max_tokens", 4097),
            ("temperature_tenths", 21),
        ] {
            let mut value_json = AssistantConfig::default().to_json();
            value_json["policy"][field] = json!(value);
            rejects(&value_json.to_string());
        }
    }

    #[test]
    fn every_connection_identity_change_revokes_consent() {
        for replacement in [
            ModelConnection {
                protocol: ModelProtocol::OpenAiCompatible,
                ..cloud_connection()
            },
            ModelConnection {
                endpoint: "https://another.example/v1/chat/completions".into(),
                ..cloud_connection()
            },
            ModelConnection {
                model: "different-model".into(),
                ..cloud_connection()
            },
            ModelConnection {
                api_key_env: Some("SUZAKU_OTHER_TEST_KEY".into()),
                ..cloud_connection()
            },
            ModelConnection::from(&ModelProviderConfig::default()),
        ] {
            let mut config = cloud_config();
            config.set_connection(Some(replacement.clone())).unwrap();
            assert!(config.connection == Some(replacement));
            assert!(!config.cloud_consent);
            assert!(config.enabled);
            assert!(config.policy == AssistantPolicy::default());
        }
    }

    #[test]
    fn same_identity_retains_consent_but_still_validates_complete_candidate() {
        let mut config = cloud_config();
        config.set_connection(Some(cloud_connection())).unwrap();
        assert!(config.cloud_consent);
        config.policy.timeout_ms = 0;
        let original = config.clone();
        assert!(config.set_connection(Some(cloud_connection())).is_err());
        assert!(config == original);
    }

    #[test]
    fn rejected_connection_change_leaves_all_settings_intact() {
        let mut config = cloud_config();
        config.policy.max_tokens = 2000;
        let original = config.clone();
        assert!(
            config
                .set_connection(Some(ModelConnection {
                    endpoint: "https://user:secret@models.example/chat/completions".into(),
                    ..cloud_connection()
                }))
                .is_err()
        );
        assert!(config == original);
        assert!(config.set_connection(None).is_err());
        assert!(config == original);
    }

    #[test]
    fn disabled_connection_can_be_removed_and_removal_revokes_consent() {
        let mut config = cloud_config();
        config.enabled = false;
        config.set_connection(None).unwrap();
        assert!(config.connection.is_none());
        assert!(!config.cloud_consent);
        assert!(!config.enabled);
    }

    #[test]
    fn strict_json_round_trips_disabled_local_and_cloud_settings() {
        for config in [
            AssistantConfig::default(),
            AssistantConfig {
                enabled: true,
                connection: Some(ModelConnection::from(&ModelProviderConfig::default())),
                ..Default::default()
            },
            cloud_config(),
        ] {
            assert!(AssistantConfig::from_json(&config.to_json().to_string()).unwrap() == config);
        }
    }

    #[test]
    fn strict_json_rejects_unknown_and_missing_fields_at_every_level() {
        for path in ["top", "policy", "connection"] {
            let mut value = cloud_config().to_json();
            let fields = match path {
                "policy" => value["policy"].as_object_mut().unwrap(),
                "connection" => value["connection"].as_object_mut().unwrap(),
                _ => value.as_object_mut().unwrap(),
            };
            fields.insert("api_key".into(), json!("SYNTHETIC_RAW_KEY"));
            rejects(&value.to_string());
        }
        for field in ["format", "enabled", "connection", "cloud_consent", "policy"] {
            let mut value = cloud_config().to_json();
            value.as_object_mut().unwrap().remove(field);
            rejects(&value.to_string());
        }
        for field in ["timeout_ms", "max_tokens", "temperature_tenths"] {
            let mut value = cloud_config().to_json();
            value["policy"].as_object_mut().unwrap().remove(field);
            rejects(&value.to_string());
        }
        for field in ["scope", "protocol", "endpoint", "model", "api_key_env"] {
            let mut value = cloud_config().to_json();
            value["connection"].as_object_mut().unwrap().remove(field);
            rejects(&value.to_string());
        }
    }

    #[test]
    fn strict_json_rejects_wrong_types_and_numeric_coercions() {
        for value in [
            Value::Null,
            json!([]),
            json!(true),
            json!("settings"),
            json!(1),
        ] {
            rejects(&value.to_string());
        }
        for (field, invalid) in [
            ("format", json!("1")),
            ("format", json!(1.0)),
            ("format", json!(2)),
            ("format", json!(false)),
            ("enabled", json!(1)),
            ("enabled", Value::Null),
            ("cloud_consent", json!("true")),
            ("cloud_consent", Value::Null),
            ("connection", json!([])),
            ("connection", json!(false)),
            ("policy", Value::Null),
            ("policy", json!([])),
        ] {
            let mut value = cloud_config().to_json();
            value[field] = invalid;
            rejects(&value.to_string());
        }
        for field in ["timeout_ms", "max_tokens", "temperature_tenths"] {
            for invalid in [json!("1"), json!(1.0), json!(-1), json!(true), Value::Null] {
                let mut value = cloud_config().to_json();
                value["policy"][field] = invalid;
                rejects(&value.to_string());
            }
        }
        for field in ["max_tokens", "temperature_tenths"] {
            let mut value = cloud_config().to_json();
            value["policy"][field] = json!(u64::from(u32::MAX) + 1);
            rejects(&value.to_string());
        }
    }

    #[test]
    fn strict_json_rejects_duplicate_keys_including_escaped_and_nested_names() {
        let raw = cloud_config().to_json().to_string();
        for duplicate in [
            raw.replacen("{", "{\"enabled\":true,", 1),
            raw.replacen("{", "{\"enab\\u006ced\":true,", 1),
            raw.replace("\"policy\":{", "\"policy\":{\"max_tokens\":1,"),
            raw.replace("\"connection\":{", "\"connection\":{\"model\":\"other\","),
        ] {
            rejects(&duplicate);
        }
    }

    #[test]
    fn strict_json_accepts_exact_byte_limit_and_rejects_larger_or_malformed_input() {
        let mut raw = AssistantConfig::default().to_json().to_string();
        raw.push_str(&" ".repeat(MAX_CONFIG_BYTES - raw.len()));
        assert_eq!(raw.len(), MAX_CONFIG_BYTES);
        assert!(AssistantConfig::from_json(&raw).is_ok());
        raw.push(' ');
        rejects(&raw);
        for malformed in ["", "{", "{} trailing", "[]", "{} {}"] {
            rejects(malformed);
        }
        let mut overflow = AssistantConfig::default().to_json().to_string();
        overflow = overflow.replace("30000", "18446744073709551616");
        rejects(&overflow);
    }
}
