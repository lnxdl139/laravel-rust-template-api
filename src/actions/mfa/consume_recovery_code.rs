use subtle::ConstantTimeEq;

use crate::events::RecoveryCodeUsedEvent;
use crate::lang::Locale;
use crate::models::Account;

pub async fn run(account: &mut Account, code: &str, locale: Locale) -> laravel::Result<bool> {
    let Some(mut locked) = account.lock_for_update().await? else {
        return Ok(false);
    };

    if !locked.has_confirmed_totp() {
        return Ok(false);
    }

    let mut codes = locked.recovery_codes();
    let mut matched_idx = None;
    for (idx, stored) in codes.iter().enumerate() {
        if bool::from(stored.as_bytes().ct_eq(code.as_bytes())) {
            matched_idx = Some(idx);
        }
    }

    let Some(idx) = matched_idx else {
        return Ok(false);
    };

    codes.remove(idx);
    locked.set_recovery_codes(codes.clone()).await?;
    *account = locked;

    RecoveryCodeUsedEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        remaining: codes.len(),
        locale,
    }
    .dispatch()
    .await?;

    Ok(true)
}
