use serde::{Deserialize, Serialize};

/// Second factors a user can complete a login challenge with.
///
/// Passkeys are handled by the `laravel-rust-passkeys` crate's own login and confirmation
/// routes, outside the MFA challenge flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MfaMethod {
    Totp,
    Email,
    RecoveryCode,
}

impl MfaMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Totp => "totp",
            Self::Email => "email",
            Self::RecoveryCode => "recovery_code",
        }
    }

    pub fn from_str_value(s: &str) -> Option<Self> {
        match s {
            "totp" => Some(Self::Totp),
            "email" => Some(Self::Email),
            "recovery_code" => Some(Self::RecoveryCode),
            _ => None,
        }
    }
}
