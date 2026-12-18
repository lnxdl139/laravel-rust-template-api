use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TotpSetupData {
    pub secret: String,
    pub otpauth_url: String,
    pub qr_code_svg: String,
}
