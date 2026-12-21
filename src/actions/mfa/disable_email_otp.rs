use crate::enums::MfaMethod;
use crate::events::MfaDisabledEvent;
use crate::exceptions::{ApiException, MfaException};
use crate::lang::Locale;
use crate::models::Account;

pub async fn run(account: &mut Account, locale: Locale) -> Result<(), ApiException> {
    if !account.has_email_otp_enabled() {
        return Err(MfaException::email_otp_not_enabled());
    }

    account
        .set_email_otp_enabled(false)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    MfaDisabledEvent {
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
