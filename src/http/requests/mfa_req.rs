use serde_json::Value;

use crate::rules::{ChallengeMfaMethodRule, ExactDigits, NonEmptyObjectJson};

#[laravel::input]
#[validate(anyone)]
pub struct MfaChallengeInput {
    #[validate(required, max_length(255))]
    pub challenge_token: String,
    #[validate(max_length(255))]
    pub device_name: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct VerifyMfaChallengeInput {
    #[validate(required, max_length(255))]
    pub challenge_token: String,
    #[validate(required, ChallengeMfaMethodRule)]
    pub method: String,
    #[validate(required, max_length(64))]
    pub code: String,
    pub remember_device: Option<bool>,
    #[validate(max_length(255))]
    pub device_name: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTotpInput {
    #[validate(required, ExactDigits(6))]
    pub code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StorePasskeyInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, NonEmptyObjectJson)]
    pub credential: Value,
}

#[laravel::input]
#[validate(anyone)]
pub struct VerifyMfaPasskeyInput {
    #[validate(required, max_length(255))]
    pub challenge_token: String,
    #[validate(required, NonEmptyObjectJson)]
    pub credential: Value,
    pub remember_device: Option<bool>,
    #[validate(max_length(255))]
    pub device_name: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PasskeyLoginInput {
    #[validate(required, max_length(255))]
    pub options_token: String,
    #[validate(required, NonEmptyObjectJson)]
    pub credential: Value,
    #[validate(max_length(255))]
    pub device_name: Option<String>,
}
