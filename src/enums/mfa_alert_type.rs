use serde::{Deserialize, Serialize};

/// Security changes the account owner is alerted about by email.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MfaAlertType {
    MethodEnabled,
    MethodDisabled,
    RecoveryCodeUsed,
}

impl MfaAlertType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MethodEnabled => "method_enabled",
            Self::MethodDisabled => "method_disabled",
            Self::RecoveryCodeUsed => "recovery_code_used",
        }
    }
}
