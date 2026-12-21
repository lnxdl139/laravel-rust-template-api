use laravel::db::{self, FromRow, col};
use laravel::hash;
use laravel::time::Timestamp;

use crate::actions::mfa;
use crate::config::auth::AuthSettings;
use crate::enums::AuthGuard;
use crate::events::{PasswordResetCompleted, UserPasswordChangedEvent, UserVerified};
use crate::exceptions::{ApiException, AuthException};
use crate::models::Account;
use crate::rules::normalize_email;

#[derive(FromRow)]
struct PasswordResetRow {
    token: String,
    created_at: Option<Timestamp>,
}

pub async fn run(guard: AuthGuard, email: &str, token: &str, new_password: &str) -> Result<(), ApiException> {
    let normalized = normalize_email(email);
    let table = guard.password_reset_table();
    let row: Option<PasswordResetRow> = db::table(table)
        .select(["token", "created_at"])
        .filter(col("email").eq(&normalized))
        .first()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let Some(row) = row else {
        return Err(AuthException::invalid_reset_token());
    };

    let stored_hash = row.token;
    let created_at = row.created_at;

    let cfg = laravel::config();
    let settings = cfg.section::<AuthSettings>();
    let expire_secs = (settings.password_reset_expire_minutes(guard) as i64) * 60;
    let now_ts = laravel::now().timestamp();

    let is_expired = created_at
        .map(|ts| ts.as_second().saturating_add(expire_secs) < now_ts.as_second())
        .unwrap_or(true);

    if is_expired {
        return Err(AuthException::invalid_reset_token());
    }

    let parsed_hash = hash::PasswordHash::from(stored_hash.as_str());

    if !hash::check(token, &parsed_hash).await {
        return Err(AuthException::invalid_reset_token());
    }

    let Some(mut account) = Account::find_by_guard_and_email(guard, &normalized)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
    else {
        return Err(AuthException::invalid_reset_token());
    };

    let was_unverified = !account.has_verified_email();

    account
        .update_password(new_password)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;
    account
        .revoke_all_tokens()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    db::table(table)
        .filter(col("email").eq(&normalized))
        .delete()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if was_unverified {
        mfa::wipe_mfa_factors::run(&mut account)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?;
        account
            .mark_email_verified()
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?;

        if let Account::User(ref u) = account {
            UserVerified { user_id: u.id }
                .dispatch()
                .await
                .map_err(|_| ApiException::localized("server.error", 500))?;
        }
    }

    PasswordResetCompleted {
        guard,
        account_id: account.id(),
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    UserPasswordChangedEvent {
        guard,
        account_id: account.id(),
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}
