use laravel::mail;
use laravel::model::update;
use laravel::time::Timestamp;
use subtle::ConstantTimeEq;

use crate::actions::auth::logout_everywhere;
use crate::enums::{AuthGuard, QueuePriority};
use crate::events::{UserEmailChangedEvent, UserPasswordChangedEvent};
use crate::exceptions::{AccountException, ApiException};
use crate::lang::Locale;
use crate::mail::{EmailChangeRequestedMail, VerifyNewEmailMail};
use crate::models::{Account, PersonalAccessToken, User};
use crate::rules::normalize_email;
use crate::support::http::sha1_hex;

pub async fn update_user_profile(
    user: &mut User,
    name: Option<&str>,
    requested_email: Option<&str>,
    locale: Locale,
) -> laravel::Result<()> {
    let new_name = name.map(str::to_owned).unwrap_or_else(|| user.name.clone());
    let requested = requested_email.map(normalize_email);
    let email_change_requested = requested.as_deref().is_some_and(|e| !e.is_empty() && e != user.email);

    if let Some(pending) = requested.as_ref().filter(|_| email_change_requested) {
        let now = laravel::now().timestamp();
        update!(user {
            name: new_name,
            pending_email: Some(pending.clone()),
            pending_email_requested_at: Some(now),
        })
        .await?;
    } else {
        update!(user { name: new_name }).await?;
    }

    if let Some(pending) = requested.filter(|_| email_change_requested) {
        let (confirmation_url, expire_minutes) = VerifyNewEmailMail::build_url(user.id, &pending)?;

        mail::to(pending.as_str())
            .queue(VerifyNewEmailMail {
                locale,
                confirmation_url,
                expire_minutes,
            })
            .on_queue(QueuePriority::Default.as_str())
            .await?;

        mail::to(&*user)
            .queue(EmailChangeRequestedMail { locale })
            .on_queue(QueuePriority::Default.as_str())
            .await?;
    }

    Ok(())
}

pub async fn confirm_email_change(user: &mut User, hash_param: &str) -> Result<(), ApiException> {
    let Some(pending_email) = user.pending_email.clone() else {
        return Err(AccountException::email_change_link_invalid());
    };

    let expected = sha1_hex(&pending_email);
    if !bool::from(expected.as_bytes().ct_eq(hash_param.as_bytes())) {
        return Err(AccountException::email_change_link_invalid());
    }

    let taken = User::query()
        .filter(User::email.eq(&pending_email) & User::id.ne(user.id) & User::deleted_at.is_null())
        .exists()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if taken {
        return Err(AccountException::email_taken());
    }

    let previous_email = user.email.clone();
    let now = laravel::now().timestamp();

    update!(user {
        email: pending_email.clone(),
        email_verified_at: Some(now),
        pending_email: None::<String>,
        pending_email_requested_at: None::<Timestamp>,
    })
    .await
    .map_err(|_| AccountException::email_taken())?;

    let account = Account::User(user.clone());
    logout_everywhere(&account)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    UserEmailChangedEvent {
        user_id: user.id,
        previous_email,
        current_email: pending_email,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn cancel_email_change(user: &mut User) -> Result<(), ApiException> {
    if user.pending_email.is_none() {
        return Err(AccountException::no_pending_email_change());
    }

    update!(user {
        pending_email: None::<String>,
        pending_email_requested_at: None::<Timestamp>,
    })
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn delete_own_user_account(user: &mut User) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let account = Account::User(user.clone());
    account.revoke_all_tokens().await?;
    account.delete_passkeys().await?;
    update!(user { deleted_at: Some(now) }).await?;
    logout_everywhere(&account).await?;
    Ok(())
}

pub async fn change_password(
    account: &mut Account,
    new_password: &str,
    current_token: Option<&PersonalAccessToken>,
) -> laravel::Result<()> {
    account.update_password(new_password).await?;

    if let Some(token) = current_token {
        let mut keep = vec![token.id];
        if let Some(refresh_id) = token.refresh_token_id {
            keep.push(refresh_id);
        }
        account.revoke_tokens_except(&keep).await?;
    } else {
        account.revoke_all_tokens().await?;
    }

    UserPasswordChangedEvent {
        guard: account.guard(),
        account_id: account.id(),
    }
    .dispatch()
    .await?;

    Ok(())
}

pub async fn update_manager_profile(manager: &mut crate::models::Manager, name: Option<&str>) -> laravel::Result<()> {
    if let Some(new_name) = name {
        update!(manager {
            name: new_name.to_owned()
        })
        .await?;
    }
    Ok(())
}

pub fn session_guard_or_user(account: &Account) -> AuthGuard {
    account.guard()
}
