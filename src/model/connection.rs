//! Shared recipient identity, without caller-specific prompts, consent or budgets.
use super::{
    DEFAULT_MODEL, ModelProtocol, ModelProviderConfig, ModelScope, is_local_llm_endpoint, transport,
};
use crate::prediction::PredictionError;
use serde_json::{Value, json};

/// A model connection stores only a credential reference, never a credential value.
/// Construction, validation and JSON conversion do not read credentials or use the network.
#[derive(Clone, PartialEq, Eq)]
pub struct ModelConnection {
    pub scope: ModelScope,
    pub protocol: ModelProtocol,
    pub endpoint: String,
    pub model: String,
    pub api_key_env: Option<String>,
}

impl From<&ModelProviderConfig> for ModelConnection {
    fn from(config: &ModelProviderConfig) -> Self {
        Self {
            scope: config.scope,
            protocol: config.protocol,
            endpoint: config.endpoint.clone(),
            model: config.model.clone(),
            api_key_env: config.api_key_env.clone(),
        }
    }
}

impl ModelConnection {
    pub fn validate(&self) -> Result<(), PredictionError> {
        validate_connection(
            self.scope,
            &self.endpoint,
            &self.model,
            self.api_key_env.as_deref(),
        )
    }

    pub fn to_json(&self) -> Value {
        json!({
            "scope": self.scope.id(),
            "protocol": self.protocol.id(),
            "endpoint": self.endpoint,
            "model": self.model,
            "api_key_env": self.api_key_env,
        })
    }

    /// Parse the complete connection schema, rejecting unknown or omitted fields.
    pub fn from_json(value: &Value) -> Result<Self, PredictionError> {
        let invalid = || PredictionError::InvalidEndpoint;
        let object = value.as_object().ok_or_else(invalid)?;
        const FIELDS: [&str; 5] = ["scope", "protocol", "endpoint", "model", "api_key_env"];
        if object.len() != FIELDS.len() || FIELDS.iter().any(|field| !object.contains_key(*field)) {
            return Err(invalid());
        }
        let scope = match object["scope"].as_str() {
            Some("local") => ModelScope::Local,
            Some("cloud") => ModelScope::Cloud,
            _ => return Err(invalid()),
        };
        let protocol = match object["protocol"].as_str() {
            Some("auto") => ModelProtocol::Auto,
            Some("ollama") => ModelProtocol::Ollama,
            Some("openai-compatible") => ModelProtocol::OpenAiCompatible,
            Some("chat-completions") => ModelProtocol::ChatCompletions,
            Some("chat-completions-low") => ModelProtocol::ChatCompletionsReasoning,
            _ => return Err(invalid()),
        };
        let endpoint = object["endpoint"].as_str().ok_or_else(invalid)?.to_owned();
        let model = object["model"].as_str().ok_or_else(invalid)?.to_owned();
        let api_key_env = match &object["api_key_env"] {
            Value::Null => None,
            Value::String(name) => Some(name.clone()),
            _ => return Err(invalid()),
        };
        let connection = Self {
            scope,
            protocol,
            endpoint,
            model,
            api_key_env,
        };
        connection.validate()?;
        Ok(connection)
    }
}

// Keep the provider and shared connection on identical rules and error precedence,
// without allocating owned strings merely to validate a provider configuration.
pub(super) fn validate_connection(
    scope: ModelScope,
    endpoint: &str,
    model: &str,
    api_key_env: Option<&str>,
) -> Result<(), PredictionError> {
    if model.trim().is_empty() || model.len() > 256 || model.chars().any(char::is_control) {
        return Err(PredictionError::InvalidEndpoint);
    }
    if api_key_env.is_some_and(|name| !valid_reference(name)) {
        return Err(PredictionError::MissingCredentials);
    }
    match scope {
        ModelScope::Local if !is_local_llm_endpoint(endpoint) || api_key_env.is_some() => {
            Err(PredictionError::InvalidEndpoint)
        }
        ModelScope::Cloud if !transport::is_cloud_endpoint(endpoint) || model == DEFAULT_MODEL => {
            Err(PredictionError::InvalidEndpoint)
        }
        _ => Ok(()),
    }
}

fn valid_reference(name: &str) -> bool {
    #[cfg(target_os = "linux")]
    if let Some(slot) = name.strip_prefix("keyring:") {
        return super::keyring::valid_slot(slot);
    }
    transport::valid_env_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloud_config() -> ModelProviderConfig {
        ModelProviderConfig {
            scope: ModelScope::Cloud,
            protocol: ModelProtocol::ChatCompletionsReasoning,
            endpoint: "https://example.invalid/v1/chat/completions".into(),
            model: "synthetic-model".into(),
            api_key_env: Some("SUZAKU_SYNTHETIC_CONNECTION_KEY".into()),
            ..Default::default()
        }
    }

    #[test]
    fn provider_conversion_copies_only_recipient_identity() {
        let original = cloud_config();
        let mut preferences = original.clone();
        preferences.cloud_consent = !original.cloud_consent;
        preferences.system_prompt = "caller-specific instruction".into();
        preferences.max_tokens = 1000;
        preferences.temperature_tenths = 9;
        preferences.timeout_ms = 99_000;
        preferences.handwriting_hint = Some("caller-specific hint".into());
        let connection = ModelConnection::from(&original);
        assert!(connection == ModelConnection::from(&preferences));
        assert!(original.same_identity(&preferences));
        assert_eq!(connection.scope, original.scope);
        assert_eq!(connection.protocol, original.protocol);
        assert_eq!(connection.endpoint, original.endpoint);
        assert_eq!(connection.model, original.model);
        assert_eq!(connection.api_key_env, original.api_key_env);

        for field in ["scope", "protocol", "endpoint", "model", "api_key_env"] {
            let mut changed = original.clone();
            match field {
                "scope" => changed.scope = ModelScope::Local,
                "protocol" => changed.protocol = ModelProtocol::Ollama,
                "endpoint" => changed.endpoint = "https://other.invalid/v1/chat/completions".into(),
                "model" => changed.model = "other-model".into(),
                "api_key_env" => changed.api_key_env = Some("ANOTHER_KEY_REFERENCE".into()),
                _ => unreachable!(),
            }
            assert!(connection != ModelConnection::from(&changed), "{field}");
            assert!(!original.same_identity(&changed), "{field}");
        }
    }

    #[test]
    fn validation_preserves_provider_rules_and_error_precedence() {
        let local = ModelProviderConfig::default();
        let cloud = cloud_config();
        for base in [&local, &cloud] {
            assert_eq!(ModelConnection::from(base).validate(), Ok(()));
            assert_eq!(base.validate(), Ok(()));
            for model in [
                String::new(),
                " ".into(),
                "x".repeat(257),
                "bad\nmodel".into(),
            ] {
                let config = ModelProviderConfig {
                    model,
                    api_key_env: Some("bad-reference".into()),
                    ..base.clone()
                };
                assert_eq!(config.validate(), Err(PredictionError::InvalidEndpoint));
                assert_eq!(ModelConnection::from(&config).validate(), config.validate());
            }
            for name in [
                String::new(),
                "bad-reference".into(),
                "1KEY".into(),
                "x".repeat(129),
            ] {
                let config = ModelProviderConfig {
                    api_key_env: Some(name),
                    endpoint: "invalid endpoint".into(),
                    ..base.clone()
                };
                assert_eq!(config.validate(), Err(PredictionError::MissingCredentials));
                assert_eq!(ModelConnection::from(&config).validate(), config.validate());
            }
        }
        for config in [
            ModelProviderConfig {
                api_key_env: Some("VALID_REFERENCE".into()),
                ..local.clone()
            },
            ModelProviderConfig {
                endpoint: "https://remote.invalid/api/chat".into(),
                ..local
            },
            ModelProviderConfig {
                endpoint: "http://remote.invalid/v1/chat/completions".into(),
                ..cloud.clone()
            },
            ModelProviderConfig {
                model: DEFAULT_MODEL.into(),
                ..cloud.clone()
            },
        ] {
            assert_eq!(config.validate(), Err(PredictionError::InvalidEndpoint));
            assert_eq!(ModelConnection::from(&config).validate(), config.validate());
        }
        // Neither a credential value nor cloud consent is required for pure validation.
        let config = ModelProviderConfig {
            api_key_env: None,
            cloud_consent: false,
            ..cloud
        };
        assert_eq!(config.validate(), Ok(()));
        assert_eq!(ModelConnection::from(&config).validate(), Ok(()));
    }

    #[test]
    fn json_round_trip_has_only_the_five_connection_fields() {
        for scope in [ModelScope::Local, ModelScope::Cloud] {
            for protocol in [
                ModelProtocol::Auto,
                ModelProtocol::Ollama,
                ModelProtocol::OpenAiCompatible,
                ModelProtocol::ChatCompletions,
                ModelProtocol::ChatCompletionsReasoning,
            ] {
                let config = ModelProviderConfig {
                    protocol,
                    ..match scope {
                        ModelScope::Local => ModelProviderConfig::default(),
                        ModelScope::Cloud => cloud_config(),
                    }
                };
                let connection = ModelConnection::from(&config);
                let value = connection.to_json();
                assert_eq!(value.as_object().unwrap().len(), 5);
                assert_eq!(value["scope"], scope.id());
                assert_eq!(value["protocol"], protocol.id());
                assert_eq!(value["endpoint"], config.endpoint);
                assert_eq!(value["model"], config.model);
                assert_eq!(value["api_key_env"], json!(config.api_key_env));
                assert!(
                    ModelConnection::from_json(&value).is_ok_and(|parsed| parsed == connection)
                );
            }
        }
    }

    #[test]
    fn json_rejects_unknown_missing_or_mistyped_fields_and_raw_keys() {
        let valid = ModelConnection::from(&cloud_config()).to_json();
        for field in [
            "cloud_consent",
            "system_prompt",
            "max_tokens",
            "temperature_tenths",
            "timeout_ms",
            "handwriting_hint",
            "api_key",
            "token",
            "unknown",
        ] {
            let mut value = valid.clone();
            value[field] = json!("synthetic value");
            assert!(matches!(
                ModelConnection::from_json(&value),
                Err(PredictionError::InvalidEndpoint)
            ));
        }
        for field in ["scope", "protocol", "endpoint", "model", "api_key_env"] {
            let mut value = valid.clone();
            value.as_object_mut().unwrap().remove(field);
            assert!(matches!(
                ModelConnection::from_json(&value),
                Err(PredictionError::InvalidEndpoint)
            ));
            for wrong_type in [json!(1), json!(true), json!([]), json!({})] {
                let mut value = valid.clone();
                value[field] = wrong_type;
                assert!(matches!(
                    ModelConnection::from_json(&value),
                    Err(PredictionError::InvalidEndpoint)
                ));
            }
        }
        for invalid in [Value::Null, json!([]), json!(true), json!("connection")] {
            assert!(matches!(
                ModelConnection::from_json(&invalid),
                Err(PredictionError::InvalidEndpoint)
            ));
        }
        for (field, replacement) in [
            ("scope", json!("remote")),
            ("protocol", json!("chat-completions-high")),
            ("scope", Value::Null),
            ("protocol", Value::Null),
            ("endpoint", Value::Null),
            ("model", Value::Null),
        ] {
            let mut value = valid.clone();
            value[field] = replacement;
            assert!(matches!(
                ModelConnection::from_json(&value),
                Err(PredictionError::InvalidEndpoint)
            ));
        }
        for reference in [
            "",
            "sk-synthetic-key",
            "1INVALID",
            "KEY WITH SPACES",
            "KEY\n",
        ] {
            let mut value = valid.clone();
            value["api_key_env"] = json!(reference);
            assert!(matches!(
                ModelConnection::from_json(&value),
                Err(PredictionError::MissingCredentials)
            ));
        }
        let mut unauthenticated = valid;
        unauthenticated["api_key_env"] = Value::Null;
        assert!(ModelConnection::from_json(&unauthenticated).is_ok());
    }
}
