use laravel::auth::MustVerifyEmail;
use laravel::db::{self, FromRow, col, values};
use laravel::hash;
use laravel::mail;
use laravel::model::{create, update};
use laravel::time::{Timestamp, ToSpan};
use subtle::ConstantTimeEq;

use crate::actions::mfa;
use crate::config::auth::AuthSettings;
use crate::data::{LoginResult, TokenPairData};
use crate::enums::{AuthGuard, QueuePriority, TokenAbility, UserStatus};
use crate::events::{
    PasswordResetCompleted, UserLoggedOutEverywhereEvent, UserPasswordChangedEvent, UserRegistered, UserVerified,
};
use crate::exceptions::{ApiException, AuthException};
use crate::lang::Locale;
use crate::mail::{ResetPasswordMail, VerifyEmailMail};
use crate::models::{Account, PersonalAccessToken, User};
use crate::rules::normalize_email;
use crate::support::http::{sha1_hex, truncate_user_agent};

#[derive(FromRow)]
struct PasswordResetRow {
    token: String,
    created_at: Option<Timestamp>,
}

pub async fn issue_token_pair(
    account: &Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<TokenPairData> {
    let cfg = laravel::config();
    let settings = cfg.section::<AuthSettings>();
    let now = laravel::now().timestamp();
    let access_expires_at = now + (settings.access_token_ttl_minutes() as i64).minutes();
    let refresh_expires_at = now + (settings.refresh_token_ttl_minutes() as i64).minutes();

    let (refresh_row, plain_refresh) = create_token_row(
        account,
        device_name,
        TokenAbility::RefreshToken,
        refresh_expires_at,
        None,
        ip_address,
        user_agent,
    )
    .await?;

    let (_, plain_access) = create_token_row(
        account,
        device_name,
        TokenAbility::AccessApi,
        access_expires_at,
        Some(refresh_row.id),
        ip_address,
        user_agent,
    )
    .await?;

    Ok(TokenPairData {
        access_token: plain_access,
        access_token_expires_at: access_expires_at,
        refresh_token: plain_refresh,
        refresh_token_expires_at: refresh_expires_at,
    })
}

async fn create_token_row(
    account: &Account,
    name: &str,
    ability: TokenAbility,
    expires_at: Timestamp,
    refresh_token_id: Option<u64>,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<(PersonalAccessToken, String)> {
    let secret = laravel::str::random(40);
    let token_hash = PersonalAccessToken::hash_token(&secret);

    let row = create!(PersonalAccessToken {
        tokenable_type: account.morph_type().to_owned(),
        tokenable_id: account.id(),
        name: name.to_owned(),
        token: token_hash,
        abilities: Some(ability.json_array()),
        refresh_token_id: refresh_token_id,
        ip_address: ip_address.map(str::to_owned),
        user_agent: user_agent.map(str::to_owned),
        expires_at: Some(expires_at),
    })
    .await?;

    let plain = format!("{}|{}", row.id, secret);
    Ok((row, plain))
}

pub async fn issue_session_tokens(
    account: &Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<TokenPairData> {
    let truncated_ua = truncate_user_agent(user_agent);
    issue_token_pair(account, device_name, ip_address, truncated_ua.as_deref()).await
}

pub async fn sign_in_account(
    account: &mut Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<TokenPairData> {
    account.touch_last_login().await?;
    issue_session_tokens(account, device_name, ip_address, user_agent).await
}

pub async fn login(
    guard: AuthGuard,
    email: &str,
    password: &str,
    device_name: &str,
    trusted_device_token: Option<&str>,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<LoginResult, ApiException> {
    let normalized = normalize_email(email);
    let account = Account::find_by_guard_and_email(guard, &normalized)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let Some(mut account) = account else {
        // Constant-time-comparable work for unknown accounts.
        let _ = hash::make(password).await;
        return Err(AuthException::invalid_credentials());
    };

    if !hash::check(password, account.password_hash()).await {
        return Err(AuthException::invalid_credentials());
    }

    if !account.is_active() {
        return Err(AuthException::account_disabled());
    }

    if let Some(challenge) = mfa::challenge_gate(&account, trusted_device_token)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
    {
        return Ok(LoginResult::Challenge(challenge));
    }

    let tokens = sign_in_account(&mut account, device_name, ip_address, user_agent)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(LoginResult::Tokens(tokens))
}

pub async fn refresh_token(
    guard: AuthGuard,
    refresh_token: &PersonalAccessToken,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<TokenPairData, ApiException> {
    if !refresh_token.is_refresh_token() {
        return Err(AuthException::invalid_refresh_token());
    }

    let deleted = PersonalAccessToken::query()
        .filter(PersonalAccessToken::id.eq(refresh_token.id))
        .delete()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if deleted == 0 {
        return Err(AuthException::invalid_refresh_token());
    }

    let Some(account) = Account::find_by_guard_and_id(guard, refresh_token.tokenable_id)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
    else {
        return Err(AuthException::invalid_refresh_token());
    };

    if !account.is_active() {
        return Err(AuthException::account_disabled());
    }

    issue_session_tokens(&account, &refresh_token.name, ip_address, user_agent)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))
}

pub async fn register_user(
    name: &str,
    email: &str,
    password: &str,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
    locale: Locale,
) -> laravel::Result<(User, TokenPairData)> {
    let normalized = normalize_email(email);
    let user = create!(User {
        name: name.to_owned(),
        email: normalized.clone(),
        email_verified_at: None::<Timestamp>,
        password: password,
        status: UserStatus::Active,
    })
    .await?;

    UserRegistered {
        user_id: user.id,
        email: normalized,
        name: user.name.clone(),
        locale,
    }
    .dispatch()
    .await?;

    let account = Account::User(user.clone());
    let tokens = issue_session_tokens(&account, device_name, ip_address, user_agent).await?;

    Ok((user, tokens))
}

pub async fn resend_verification_email(user: &User, locale: Locale) -> Result<(), ApiException> {
    if user.has_verified_email() {
        return Err(AuthException::email_already_verified());
    }

    let (verification_url, expire_minutes) =
        VerifyEmailMail::build_url(user.id, &user.email).map_err(|_| ApiException::localized("server.error", 500))?;

    mail::to(user)
        .queue(VerifyEmailMail {
            locale,
            verification_url,
            expire_minutes,
        })
        .on_queue(QueuePriority::Default.as_str())
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn verify_email(user: &mut User, hash_param: &str) -> Result<(), ApiException> {
    let expected = sha1_hex(&user.email);
    if !bool::from(expected.as_bytes().ct_eq(hash_param.as_bytes())) {
        return Err(AuthException::invalid_verification_link());
    }

    if user.has_verified_email() {
        return Ok(());
    }

    let now = laravel::now().timestamp();
    update!(user {
        email_verified_at: Some(now)
    })
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    UserVerified { user_id: user.id }
        .dispatch()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn send_password_reset_link(guard: AuthGuard, email: &str, locale: Locale) -> laravel::Result<()> {
    let normalized = normalize_email(email);
    let Some(account) = Account::find_by_guard_and_email(guard, &normalized).await? else {
        return Ok(());
    };

    let table = guard.password_reset_table();
    let plain_token = laravel::str::random(64);
    let token_hash = hash::make(&plain_token).await?;
    let token_hash_str = token_hash.as_str().to_owned();
    let created_at = laravel::now().timestamp();

    db::table(table).filter(col("email").eq(&normalized)).delete().await?;
    db::table(table)
        .insert(values! {
            email: &normalized,
            token: &token_hash_str,
            created_at: created_at,
        })
        .await?;

    let (reset_url, expire_minutes) = ResetPasswordMail::build_url(guard, &plain_token, account.email());

    mail::to(&account)
        .queue(ResetPasswordMail {
            locale,
            reset_url,
            expire_minutes,
        })
        .on_queue(QueuePriority::Default.as_str())
        .await?;

    Ok(())
}

pub async fn reset_password(
    guard: AuthGuard,
    email: &str,
    token: &str,
    new_password: &str,
) -> Result<(), ApiException> {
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
        mfa::wipe_mfa_factors(&mut account)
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

pub async fn revoke_current_session(account: &Account, current_token: &PersonalAccessToken) -> laravel::Result<()> {
    let target_id = current_token.refresh_token_id.unwrap_or(current_token.id);
    PersonalAccessToken::query()
        .filter(
            PersonalAccessToken::id.eq(target_id)
                & PersonalAccessToken::tokenable_type.eq(account.morph_type())
                & PersonalAccessToken::tokenable_id.eq(account.id()),
        )
        .delete()
        .await?;
    Ok(())
}

pub async fn logout_everywhere(account: &Account) -> laravel::Result<()> {
    account.revoke_all_tokens().await?;
    UserLoggedOutEverywhereEvent {
        guard: account.guard(),
        account_id: account.id(),
    }
    .dispatch()
    .await?;
    Ok(())
}
