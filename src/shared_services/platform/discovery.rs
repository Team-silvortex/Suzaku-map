//! Bounded OIDC metadata parsing. Unknown extension fields are permitted by OIDC;
//! the security-critical fields below are required, duplicate-checked by serde,
//! and never accepted as a change to the application's configured issuer.

use reqwest::Url;
use serde::Deserialize;

const MAX_DOCUMENT_BYTES: usize = 128 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoveryError {
    InvalidIssuer,
    InvalidDocument,
    UnsupportedFlow,
    UnsafeEndpoint,
}

impl std::fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidIssuer => "Invalid configured platform issuer",
            Self::InvalidDocument => "Invalid platform discovery document",
            Self::UnsupportedFlow => "Platform does not advertise the required public-client flow",
            Self::UnsafeEndpoint => {
                "Platform discovery endpoint is not on the configured HTTPS origin"
            }
        })
    }
}

impl std::error::Error for DiscoveryError {}

/// Public metadata only; never holds a code or token.
#[derive(Deserialize)]
pub struct Discovery {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub jwks_uri: String,
    response_types_supported: Vec<String>,
    code_challenge_methods_supported: Vec<String>,
    id_token_signing_alg_values_supported: Vec<String>,
    token_endpoint_auth_methods_supported: Vec<String>,
    scopes_supported: Vec<String>,
}

impl Discovery {
    pub fn parse(body: &[u8], configured_issuer: &str) -> Result<Self, DiscoveryError> {
        let origin = parse_issuer(configured_issuer)?;
        if body.len() > MAX_DOCUMENT_BYTES {
            return Err(DiscoveryError::InvalidDocument);
        }
        let discovery: Self =
            serde_json::from_slice(body).map_err(|_| DiscoveryError::InvalidDocument)?;
        if discovery.issuer != configured_issuer {
            return Err(DiscoveryError::InvalidIssuer);
        }
        for endpoint in [
            &discovery.authorization_endpoint,
            &discovery.token_endpoint,
            &discovery.jwks_uri,
        ] {
            let url = Url::parse(endpoint).map_err(|_| DiscoveryError::UnsafeEndpoint)?;
            if url.scheme() != "https"
                || url.origin() != origin.origin()
                || !url.username().is_empty()
                || url.password().is_some()
                || url.query().is_some()
                || url.fragment().is_some()
                || endpoint.chars().any(char::is_control)
                || url.path() == "/"
                || url.path().contains('%')
                || url.path().contains('\\')
            {
                return Err(DiscoveryError::UnsafeEndpoint);
            }
        }
        for (values, required) in [
            (&discovery.response_types_supported, "code"),
            (&discovery.code_challenge_methods_supported, "S256"),
            (&discovery.id_token_signing_alg_values_supported, "RS256"),
            (&discovery.token_endpoint_auth_methods_supported, "none"),
            (&discovery.scopes_supported, "openid"),
        ] {
            if !values.iter().any(|value| value == required)
                || values
                    .iter()
                    .enumerate()
                    .any(|(index, value)| values[..index].contains(value) || value.is_empty())
            {
                return Err(DiscoveryError::UnsupportedFlow);
            }
        }
        Ok(discovery)
    }
}

fn parse_issuer(value: &str) -> Result<Url, DiscoveryError> {
    let url = Url::parse(value).map_err(|_| DiscoveryError::InvalidIssuer)?;
    if value.ends_with('/')
        || url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
        || value.chars().any(char::is_control)
    {
        return Err(DiscoveryError::InvalidIssuer);
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> serde_json::Value {
        serde_json::json!({
            "issuer": "https://identity.example.invalid",
            "authorization_endpoint": "https://identity.example.invalid/account",
            "token_endpoint": "https://identity.example.invalid/token",
            "jwks_uri": "https://identity.example.invalid/jwks",
            "response_types_supported": ["code"],
            "code_challenge_methods_supported": ["S256"],
            "id_token_signing_alg_values_supported": ["RS256"],
            "token_endpoint_auth_methods_supported": ["none"],
            "scopes_supported": ["openid"],
            "valid_oidc_extension": true
        })
    }

    #[test]
    fn public_client_metadata_is_bound_to_the_configured_issuer() {
        let bytes = serde_json::to_vec(&document()).unwrap();
        assert!(Discovery::parse(&bytes, "https://identity.example.invalid").is_ok());
        assert!(Discovery::parse(&bytes, "https://other.example.invalid").is_err());
        assert!(Discovery::parse(&bytes, "http://identity.example.invalid").is_err());
        assert!(Discovery::parse(&bytes, "https://identity.example.invalid/").is_err());
    }

    #[test]
    fn endpoint_cannot_change_origin_or_add_credentials_query_or_fragment() {
        for endpoint in [
            "https://other.example.invalid/token",
            "http://identity.example.invalid/token",
            "https://user:pass@identity.example.invalid/token",
            "https://identity.example.invalid/token?q=1",
            "https://identity.example.invalid/token#x",
            "https://identity.example.invalid/%2ftoken",
        ] {
            let mut value = document();
            value["token_endpoint"] = endpoint.into();
            assert!(
                Discovery::parse(
                    &serde_json::to_vec(&value).unwrap(),
                    "https://identity.example.invalid"
                )
                .is_err()
            );
        }
    }

    #[test]
    fn required_algorithms_cannot_be_downgraded() {
        for field in [
            "response_types_supported",
            "code_challenge_methods_supported",
            "id_token_signing_alg_values_supported",
            "token_endpoint_auth_methods_supported",
            "scopes_supported",
        ] {
            let mut value = document();
            value[field] = serde_json::json!([]);
            assert!(
                Discovery::parse(
                    &serde_json::to_vec(&value).unwrap(),
                    "https://identity.example.invalid"
                )
                .is_err()
            );
        }
    }

    #[test]
    fn duplicate_security_field_and_oversize_metadata_fail_closed() {
        let bytes = serde_json::to_string(&document()).unwrap();
        let duplicate = bytes.replacen('{', "{\"issuer\":\"https://identity.example.invalid\",", 1);
        assert!(
            Discovery::parse(duplicate.as_bytes(), "https://identity.example.invalid").is_err()
        );
        assert!(
            Discovery::parse(
                &vec![b' '; MAX_DOCUMENT_BYTES + 1],
                "https://identity.example.invalid"
            )
            .is_err()
        );
    }
}
