use crate::enums::{AuthGuard, ManagerRole, UserStatus};
use crate::events::{UserLoggedOutEverywhereEvent, UserPasswordChangedEvent};
use crate::exceptions::{ApiException, ManagerException};
use crate::models::{Account, Manager};
use crate::rules::normalize_email;
use laravel::model::update;
use laravel::time::Timestamp;

use super::other_active_super_manager_ids;

#[derive(Debug, Default)]
pub struct UpdateManagerInput {
    pub name: Option<String>,
    pub email: Option<String>,
    pub password: Option<String>,
    pub status: Option<UserStatus>,
    pub roles: Option<Vec<ManagerRole>>,
}

pub async fn run(manager: &mut Manager, input: UpdateManagerInput) -> Result<(), ApiException> {
    let original_status = manager.status;
    let next_name = input.name.unwrap_or_else(|| manager.name.clone());
    let next_email = input
        .email
        .map(|e| normalize_email(&e))
        .unwrap_or_else(|| manager.email.clone());
    let next_status = input.status.unwrap_or(manager.status);
    let email_changed = next_email != manager.email;
    let password_changed = input.password.is_some();
    let suspended = next_status != original_status && next_status == UserStatus::Suspended;

    ensure_an_active_super_manager_remains(manager, original_status, next_status, input.roles.as_deref()).await?;

    let next_verified_at = if email_changed {
        None::<Timestamp>
    } else {
        manager.email_verified_at
    };
    let next_email_otp = if email_changed {
        None::<Timestamp>
    } else {
        manager.email_otp_enabled_at
    };

    if let Some(new_password) = input.password.as_deref() {
        update!(manager {
            name: next_name,
            email: next_email,
            email_verified_at: next_verified_at,
            email_otp_enabled_at: next_email_otp,
            password: new_password,
            status: next_status,
        })
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;
    } else {
        update!(manager {
            name: next_name,
            email: next_email,
            email_verified_at: next_verified_at,
            email_otp_enabled_at: next_email_otp,
            status: next_status,
        })
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;
    }

    if let Some(roles) = input.roles.as_deref() {
        manager
            .sync_roles(roles)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?;
    }

    if password_changed || suspended || email_changed {
        Account::Manager(manager.clone())
            .revoke_all_tokens()
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?;
    }

    if password_changed {
        UserPasswordChangedEvent {
            guard: AuthGuard::Manager,
            account_id: manager.id,
        }
        .dispatch()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;
    }

    if suspended || email_changed {
        UserLoggedOutEverywhereEvent {
            guard: AuthGuard::Manager,
            account_id: manager.id,
        }
        .dispatch()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;
    }

    Ok(())
}

async fn ensure_an_active_super_manager_remains(
    manager: &Manager,
    original_status: UserStatus,
    next_status: UserStatus,
    next_roles: Option<&[ManagerRole]>,
) -> Result<(), ApiException> {
    let is_super = manager
        .has_role(ManagerRole::SuperManager)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if !is_super || original_status != UserStatus::Active {
        return Ok(());
    }

    let loses_role = next_roles.is_some_and(|roles| !roles.contains(&ManagerRole::SuperManager));
    let loses_active = next_status != UserStatus::Active;

    if !loses_role && !loses_active {
        return Ok(());
    }

    let others = other_active_super_manager_ids::run(manager.id)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if others.is_empty() {
        return Err(ManagerException::last_active_super_manager());
    }

    Ok(())
}
