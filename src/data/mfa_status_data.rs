use serde::Serialize;
use utoipa::ToSchema;

#[allow(clippy::struct_excessive_bools)]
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
