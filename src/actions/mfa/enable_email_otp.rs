use crate::enums::MfaMethod;
use crate::events::MfaEnabledEvent;
use crate::exceptions::{ApiException, MfaException};
use crate::lang::Locale;
use crate::models::Account;

pub async fn run(account: &mut Account, locale: Locale) -> Result<(), ApiException> {
    if account.has_email_otp_enabled() {
        return Err(MfaException::email_otp_already_enabled());
    }

    if account
        .has_strong_mfa_factor()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
    {
        return Err(MfaException::email_otp_not_allowed_with_strong_factor());
    }

    account
        .set_email_otp_enabled(true)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    MfaEnabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Email,
        locale,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}
