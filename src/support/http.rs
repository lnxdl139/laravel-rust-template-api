use std::time::{Duration, SystemTime};

use hmac::{Hmac, KeyInit, Mac};
use sha1::{Digest, Sha1};
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

pub const USER_AGENT_MAX_LENGTH: usize = 1000;
pub const DEVICE_NAME_MAX_LENGTH: usize = 255;

pub fn truncate_chars(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

pub fn truncate_user_agent(user_agent: Option<&str>) -> Option<String> {
    user_agent.map(|ua| truncate_chars(ua, USER_AGENT_MAX_LENGTH))
}

pub fn resolve_device_name(device_name: Option<&str>, user_agent: Option<&str>) -> String {
    let explicit = device_name.map(str::trim).filter(|value| !value.is_empty());
    let candidate = explicit
        .or_else(|| user_agent.map(str::trim).filter(|value| !value.is_empty()))
        .unwrap_or("Unknown device");

    truncate_chars(candidate, DEVICE_NAME_MAX_LENGTH)
}

pub fn sha1_hex(value: &str) -> String {
    let digest = Sha1::digest(value.as_bytes());
    hex::encode(digest)
}

pub struct SignedLink;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignedLinkError {
    Invalid,
    Expired,
}

impl SignedLink {
    fn sign_payload(key: &str, payload: &str) -> String {
        let Ok(mut mac) = HmacSha256::new_from_slice(key.as_bytes()) else {
            return String::new();
        };
        mac.update(payload.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    fn payload(api_route_path: &str, query: &str) -> String {
        let path = api_route_path.trim_end_matches('/');
        if query.is_empty() {
            path.to_owned()
        } else {
            format!("{path}?{query}")
        }
    }

    /// Generates `{frontend_url}{frontend_path}?expires=...&hash=...&id=...&signature=...`.
    #[allow(clippy::too_many_arguments)]
    pub fn build_frontend_url(
        app_key: &str,
        frontend_url: &str,
        frontend_path: &str,
        api_route_path: &str,
        id: u64,
        hash: &str,
        ttl_minutes: u64,
        now: SystemTime,
    ) -> laravel::Result<String> {
        let expires = now
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs()
            .saturating_add(ttl_minutes.saturating_mul(60));

        let expires_str = expires.to_string();
        let id_str = id.to_string();

        let unsigned_query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("expires", &expires_str)
            .append_pair("hash", hash)
            .append_pair("id", &id_str)
            .finish();

        let payload = Self::payload(api_route_path, &unsigned_query);
        let signature = Self::sign_payload(app_key, &payload);

        let full_query = format!("{unsigned_query}&signature={signature}");
        let base = frontend_url.trim_end_matches('/');
        let path = frontend_path.trim_start_matches('/');

        Ok(format!("{base}/{path}?{full_query}"))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn verify_params(
        app_key: &str,
        previous_keys: &[String],
        api_route_path: &str,
        id: i64,
        hash: &str,
        expires: i64,
        signature: &str,
        now: SystemTime,
    ) -> Result<(), SignedLinkError> {
        let expires_str = expires.to_string();
        let id_str = id.to_string();

        let unsigned_query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("expires", &expires_str)
            .append_pair("hash", hash)
            .append_pair("id", &id_str)
            .finish();

        let payload = Self::payload(api_route_path, &unsigned_query);

        let matched = std::iter::once(app_key)
            .chain(previous_keys.iter().map(String::as_str))
            .filter(|k| !k.is_empty())
            .any(|key| {
                let expected = Self::sign_payload(key, &payload);
                bool::from(expected.as_bytes().ct_eq(signature.as_bytes()))
            });

        if !matched {
            return Err(SignedLinkError::Invalid);
        }

        let now_secs = now
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();

        if expires < 0 || (now_secs > expires.cast_unsigned()) {
            return Err(SignedLinkError::Expired);
        }

        Ok(())
    }
}
