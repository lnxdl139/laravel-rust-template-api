use crate::data::TotpSetupData;
use crate::exceptions::{ApiException, MfaException};
use crate::models::Account;
use crate::support::totp::{generate_recovery_codes, generate_totp_secret, provisioning_uri, qr_svg};

pub async fn run(account: &mut Account) -> Result<TotpSetupData, ApiException> {
    if account.has_confirmed_totp() {
        return Err(MfaException::totp_already_enabled());
    }

    let secret = generate_totp_secret();
    let recovery_codes = generate_recovery_codes();

    account
        .enable_totp(secret.clone(), recovery_codes)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let issuer = &laravel::config().app.name;
    let otpauth_url = provisioning_uri(issuer, account.email(), &secret);
    let qr_code_svg = qr_svg(&otpauth_url);

    Ok(TotpSetupData {
        secret,
        otpauth_url,
        qr_code_svg,
    })
}
