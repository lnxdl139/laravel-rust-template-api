use laravel::hash;

use crate::actions::auth::sign_in_account;
use crate::actions::mfa;
use crate::data::LoginResult;
use crate::enums::AuthGuard;
use crate::exceptions::{ApiException, AuthException};
use crate::models::Account;
use crate::rules::normalize_email;

pub async fn run(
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

    if let Some(challenge) = mfa::challenge_gate::run(&account, trusted_device_token)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
    {
        return Ok(LoginResult::Challenge(challenge));
    }

    let tokens = sign_in_account::run(&mut account, device_name, ip_address, user_agent)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(LoginResult::Tokens(tokens))
}
