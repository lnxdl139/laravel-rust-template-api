use serde::Serialize;
use utoipa::ToSchema;

use crate::data::{
    MfaChallenge, MfaLoginResultData, MfaStatusData, RecoveryCodeStatusData, RecoveryCodesData, TokenPairData,
    TotpSetupData,
};
use crate::http::resources::api_resource::{format_opt_timestamp, format_timestamp};
use crate::models::{Passkey, TrustedDevice};
use crate::queries::{SessionItem, ValidatedQuery};

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TokenResource {
    pub mfa_required: bool,
    pub access_token: String,
    pub access_token_expires_at: String,
    pub refresh_token: String,
    pub refresh_token_expires_at: String,
    pub token_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_token: Option<String>,
}

impl TokenResource {
    pub fn from_pair(pair: &TokenPairData) -> Self {
        Self {
            mfa_required: false,
            access_token: pair.access_token.clone(),
            access_token_expires_at: format_timestamp(pair.access_token_expires_at),
            refresh_token: pair.refresh_token.clone(),
            refresh_token_expires_at: format_timestamp(pair.refresh_token_expires_at),
            token_type: "Bearer",
            device_token: None,
        }
    }

    pub fn from_mfa_result(result: &MfaLoginResultData) -> Self {
        let mut res = Self::from_pair(&result.token_pair);
        res.device_token = result.device_token.clone();
        res
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MfaChallengeResource {
    pub mfa_required: bool,
    pub challenge_token: String,
    pub methods: Vec<String>,
    pub expires_at: String,
}

impl From<&MfaChallenge> for MfaChallengeResource {
    fn from(c: &MfaChallenge) -> Self {
        Self {
            mfa_required: true,
            challenge_token: c.challenge_token.clone(),
            methods: c.methods.clone(),
            expires_at: format_timestamp(c.expires_at),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SessionResource {
    pub id: u64,
    pub device_name: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub is_current: bool,
    pub last_active_at: Option<String>,
    pub created_at: String,
    pub expires_at: Option<String>,
}

impl SessionResource {
    pub fn from_item(item: &SessionItem, current_refresh_token_id: Option<u64>) -> Self {
        Self {
            id: item.token.id,
            device_name: item.token.name.clone(),
            ip_address: item.token.ip_address.clone(),
            user_agent: item.token.user_agent.clone(),
            is_current: current_refresh_token_id == Some(item.token.id),
            last_active_at: format_opt_timestamp(item.last_active_at),
            created_at: format_timestamp(item.token.created_at),
            expires_at: format_opt_timestamp(item.token.expires_at),
        }
    }
}

pub type MfaStatusResource = MfaStatusData;
pub type TotpSetupResource = TotpSetupData;
pub type RecoveryCodeStatusResource = RecoveryCodeStatusData;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecoveryCodesResource {
    pub recovery_codes: Vec<String>,
    pub remaining: usize,
}

impl From<RecoveryCodesData> for RecoveryCodesResource {
    fn from(data: RecoveryCodesData) -> Self {
        let remaining = data.codes.len();
        Self {
            recovery_codes: data.codes,
            remaining,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PasskeyOptionsResource {
    pub options: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_token: Option<String>,
}

pub fn serialize_passkey(passkey: &Passkey, query: Option<&ValidatedQuery>) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    let keep = |field: &str| query.is_none_or(|q| q.field_selected("passkeys", field));

    map.insert("id".to_owned(), serde_json::Value::from(passkey.id));
    if keep("name") {
        map.insert("name".to_owned(), serde_json::Value::from(passkey.name.clone()));
    }
    if query.is_none() {
        map.insert(
            "authenticator".to_owned(),
            passkey
                .authenticator()
                .map_or(serde_json::Value::Null, serde_json::Value::from),
        );
    }
    if keep("last_used_at") {
        map.insert(
            "last_used_at".to_owned(),
            format_opt_timestamp(passkey.last_used_at).map_or(serde_json::Value::Null, serde_json::Value::from),
        );
    }
    if keep("created_at") {
        map.insert(
            "created_at".to_owned(),
            serde_json::Value::from(format_timestamp(passkey.created_at)),
        );
    }

    serde_json::Value::Object(map)
}

pub fn serialize_trusted_device(device: &TrustedDevice, query: Option<&ValidatedQuery>) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    let keep = |field: &str| query.is_none_or(|q| q.field_selected("trusted_devices", field));

    map.insert("id".to_owned(), serde_json::Value::from(device.id));
    if keep("name") {
        map.insert("name".to_owned(), serde_json::Value::from(device.name.clone()));
    }
    if keep("ip_address") {
        map.insert(
            "ip_address".to_owned(),
            device
                .ip_address
                .clone()
                .map_or(serde_json::Value::Null, serde_json::Value::from),
        );
    }
    if keep("user_agent") {
        map.insert(
            "user_agent".to_owned(),
            device
                .user_agent
                .clone()
                .map_or(serde_json::Value::Null, serde_json::Value::from),
        );
    }
    if keep("last_used_at") {
        map.insert(
            "last_used_at".to_owned(),
            format_opt_timestamp(device.last_used_at).map_or(serde_json::Value::Null, serde_json::Value::from),
        );
    }
    if keep("expires_at") {
        map.insert(
            "expires_at".to_owned(),
            serde_json::Value::from(format_timestamp(device.expires_at)),
        );
    }
    if keep("created_at") {
        map.insert(
            "created_at".to_owned(),
            serde_json::Value::from(format_timestamp(device.created_at)),
        );
    }

    serde_json::Value::Object(map)
}
