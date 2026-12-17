use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// The two sites of the API and the guard/model behind each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthGuard {
    User,
    Manager,
}

impl AuthGuard {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Manager => "manager",
        }
    }

    pub const fn morph_type(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Manager => "manager",
        }
    }

    pub const fn broker(self) -> &'static str {
        match self {
            Self::User => "users",
            Self::Manager => "managers",
        }
    }

    pub const fn password_reset_table(self) -> &'static str {
        match self {
            Self::User => "password_reset_tokens",
            Self::Manager => "manager_password_reset_tokens",
        }
    }

    pub const fn frontend_prefix(self) -> &'static str {
        match self {
            Self::User => "",
            Self::Manager => "/manager",
        }
    }

    pub const fn values() -> [&'static str; 2] {
        ["user", "manager"]
    }
}

/// Roles seeded by RoleSeeder (guard `manager`). Users have no roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ManagerRole {
    SuperManager,
    Manager,
}

impl ManagerRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SuperManager => "super_manager",
            Self::Manager => "manager",
        }
    }

    pub const fn values() -> [&'static str; 2] {
        ["super_manager", "manager"]
    }
}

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

/// Second factors a user can enable and complete a login challenge with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MfaMethod {
    Totp,
    Email,
    RecoveryCode,
    Passkey,
}

impl MfaMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Totp => "totp",
            Self::Email => "email",
            Self::RecoveryCode => "recovery_code",
            Self::Passkey => "passkey",
        }
    }

    pub fn from_str_value(s: &str) -> Option<Self> {
        match s {
            "totp" => Some(Self::Totp),
            "email" => Some(Self::Email),
            "recovery_code" => Some(Self::RecoveryCode),
            "passkey" => Some(Self::Passkey),
            _ => None,
        }
    }

    pub const fn values() -> [&'static str; 4] {
        ["totp", "email", "recovery_code", "passkey"]
    }
}

/// Value of `meta.pagination.type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaginationType {
    Page,
    Cursor,
    Simple,
}

/// Queue names, highest priority first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QueuePriority {
    High,
    Default,
    Low,
}

impl QueuePriority {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Default => "default",
            Self::Low => "low",
        }
    }
}

/// Sanctum-style abilities separating short-lived access tokens from refresh tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TokenAbility {
    #[serde(rename = "api")]
    AccessApi,
    #[serde(rename = "token.refresh")]
    RefreshToken,
}

impl TokenAbility {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AccessApi => "api",
            Self::RefreshToken => "token.refresh",
        }
    }

    pub fn json_array(self) -> String {
        format!("[\"{}\"]", self.as_str())
    }
}

/// Whether an account may sign in. Suspended accounts keep their data but get no tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum UserStatus {
    #[default]
    Active,
    Suspended,
}

impl UserStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
        }
    }

    pub const fn values() -> [&'static str; 2] {
        ["active", "suspended"]
    }
}
