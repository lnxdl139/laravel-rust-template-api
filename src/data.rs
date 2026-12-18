use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize)]
pub struct TokenPairData {
    pub access_token: String,
    pub access_token_expires_at: Timestamp,
    pub refresh_token: String,
    pub refresh_token_expires_at: Timestamp,
}

#[derive(Debug, Clone, Serialize)]
pub struct MfaChallenge {
    pub challenge_token: String,
    pub methods: Vec<String>,
    pub expires_at: Timestamp,
}

#[derive(Debug, Clone)]
pub enum LoginResult {
    Tokens(TokenPairData),
    Challenge(MfaChallenge),
}

#[derive(Debug, Clone)]
pub struct MfaLoginResultData {
    pub token_pair: TokenPairData,
    pub device_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MfaStatusData {
    pub enabled: bool,
    pub methods: Vec<String>,
    pub totp_enabled: bool,
    pub totp_confirmed: bool,
    pub email_otp_enabled: bool,
    pub passkeys_count: u64,
    pub recovery_codes_remaining: usize,
    pub trusted_devices_count: u64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TotpSetupData {
    pub secret: String,
    pub otpauth_url: String,
    pub qr_code_svg: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecoveryCodesData {
    pub codes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecoveryCodeStatusData {
    pub remaining: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasskeyLoginOptionsData {
    pub options_token: String,
    pub options: Value,
}
