use crate::data::RecoveryCodesData;
use crate::exceptions::{ApiException, MfaException};
use crate::models::Account;
use crate::support::totp::generate_recovery_codes;

pub async fn run(account: &mut Account) -> Result<RecoveryCodesData, ApiException> {
    if !account.has_confirmed_totp() {
        return Err(MfaException::totp_not_enabled());
    }

    let codes = generate_recovery_codes();
    account
        .set_recovery_codes(codes.clone())
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(RecoveryCodesData { codes })
}
