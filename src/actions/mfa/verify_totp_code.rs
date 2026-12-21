use crate::models::Account;
use crate::support::totp::verify_totp_with_replay_guard;

pub async fn run(account: &Account, code: &str) -> laravel::Result<bool> {
    let Some(secret) = account.two_factor_secret() else {
        return Ok(false);
    };
    verify_totp_with_replay_guard(account.morph_type(), account.id(), secret.as_str(), code).await
}
