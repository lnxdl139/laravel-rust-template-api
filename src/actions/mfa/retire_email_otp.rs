use crate::enums::MfaMethod;
use crate::events::MfaDisabledEvent;
use crate::lang::Locale;
use crate::models::Account;

pub async fn run(account: &mut Account, locale: Locale) -> laravel::Result<bool> {
    if !account.has_email_otp_enabled() || !account.has_strong_mfa_factor().await? {
        return Ok(false);
    }

    account.set_email_otp_enabled(false).await?;

    MfaDisabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Email,
        locale,
    }
    .dispatch()
    .await?;

    Ok(true)
}
