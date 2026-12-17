use laravel::http::{Next, middleware};

use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde_json::Value;

use crate::enums::{AuthGuard, ManagerRole, MfaMethod, UserStatus};
use crate::models::{Manager, User};

pub fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

#[middleware]
pub async fn normalize_email_input(mut request: Request, next: Next) -> Response {
    request.transform_input(|input| {
        if let Some(Value::String(email)) = input.get_mut("email") {
            let normalized = normalize_email(email);
            *email = normalized;
        }
    });

    next.run(request).await
}

/// Ensures no active (non-soft-deleted) account in `guard` holds this email.
pub struct UniqueActiveEmail {
    pub guard: AuthGuard,
    pub ignore_id: Option<u64>,
}

impl UniqueActiveEmail {
    pub const fn for_users(ignore_id: Option<u64>) -> Self {
        Self {
            guard: AuthGuard::User,
            ignore_id,
        }
    }

    pub const fn for_managers(ignore_id: Option<u64>) -> Self {
        Self {
            guard: AuthGuard::Manager,
            ignore_id,
        }
    }
}

impl ValidationRule for UniqueActiveEmail {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Ok(());
        };

        let email = normalize_email(raw);
        if email.is_empty() {
            return Ok(());
        }

        let exists = match (self.guard, self.ignore_id) {
            (AuthGuard::User, Some(ignore)) => {
                User::query()
                    .filter(User::email.eq(&email) & User::deleted_at.is_null() & User::id.ne(ignore))
                    .exists()
                    .await?
            }
            (AuthGuard::User, None) => {
                User::query()
                    .filter(User::email.eq(&email) & User::deleted_at.is_null())
                    .exists()
                    .await?
            }
            (AuthGuard::Manager, Some(ignore)) => {
                Manager::query()
                    .filter(Manager::email.eq(&email) & Manager::deleted_at.is_null() & Manager::id.ne(ignore))
                    .exists()
                    .await?
            }
            (AuthGuard::Manager, None) => {
                Manager::query()
                    .filter(Manager::email.eq(&email) & Manager::deleted_at.is_null())
                    .exists()
                    .await?
            }
        };

        if exists {
            return Err(field.reject("The :attribute has already been taken."));
        }

        Ok(())
    }
}

pub struct ExactDigits(pub usize);

impl ValidationRule for ExactDigits {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The :attribute field must be :digits digits."));
        };

        if raw.len() == self.0 && raw.bytes().all(|b| b.is_ascii_digit()) {
            Ok(())
        } else {
            Err(RuleError::invalid(format!(
                "The {} field must be {} digits.",
                field.name, self.0
            )))
        }
    }
}

pub struct UserStatusRule;

impl ValidationRule for UserStatusRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The selected :attribute is invalid."));
        };

        if UserStatus::values().contains(&raw) {
            Ok(())
        } else {
            Err(field.reject("The selected :attribute is invalid."))
        }
    }
}

pub struct ManagerRoleRule;

impl ValidationRule for ManagerRoleRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The selected :attribute is invalid."));
        };

        if ManagerRole::values().contains(&raw) {
            Ok(())
        } else {
            Err(field.reject("The selected :attribute is invalid."))
        }
    }
}

pub struct ChallengeMfaMethodRule;

impl ValidationRule for ChallengeMfaMethodRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(raw) = field.value.and_then(|v| v.as_str()) else {
            return Err(field.reject("The selected :attribute is invalid."));
        };

        match MfaMethod::from_str_value(raw) {
            Some(MfaMethod::Totp | MfaMethod::Email | MfaMethod::RecoveryCode) => Ok(()),
            _ => Err(field.reject("The selected :attribute is invalid.")),
        }
    }
}

pub struct NonEmptyObjectJson;

impl ValidationRule for NonEmptyObjectJson {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(val) = field.value else {
            return Err(field.reject("The :attribute field is required."));
        };

        if let Some(obj) = val.as_object()
            && !obj.is_empty()
        {
            return Ok(());
        }

        if let Some(raw) = val.as_str()
            && let Ok(parsed) = serde_json::from_str::<Value>(raw)
            && parsed.as_object().is_some_and(|o| !o.is_empty())
        {
            return Ok(());
        }

        Err(field.reject("The :attribute field must be a valid credential payload."))
    }
}
