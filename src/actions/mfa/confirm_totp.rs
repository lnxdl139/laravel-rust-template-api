use crate::actions::mfa::{retire_email_otp, verify_totp_code};
use crate::enums::MfaMethod;
use crate::events::MfaEnabledEvent;
use crate::exceptions::{ApiException, MfaException};
use crate::lang::Locale;
use crate::models::Account;

pub async fn run(account: &mut Account, code: &str, locale: Locale) -> Result<(Vec<String>, bool), ApiException> {
    if account.has_confirmed_totp() {
        return Err(MfaException::totp_already_enabled());
    }

    if !account.has_pending_totp() {
        return Err(MfaException::totp_not_pending());
    }

    let ok = verify_totp_code::run(account, code)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if !ok {
        return Err(MfaException::invalid_code());
    }

    account
        .confirm_totp()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let email_otp_disabled = retire_email_otp::run(account, locale)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    MfaEnabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Totp,
        locale,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok((account.recovery_codes(), email_otp_disabled))
}
