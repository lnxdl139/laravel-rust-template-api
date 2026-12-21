use crate::data::MfaStatusData;
use crate::models::Account;

pub async fn run(account: &Account) -> laravel::Result<MfaStatusData> {
    let methods = account.available_mfa_methods().await?;
    let enabled = account.has_mfa_enabled().await?;
    let passkeys_count = account.passkeys_count().await?;
    let trusted_devices_count = account.active_trusted_devices_count().await?;

    Ok(MfaStatusData {
        enabled,
        methods: methods.into_iter().map(|m| m.as_str().to_owned()).collect(),
        totp_enabled: account.has_confirmed_totp() || account.has_pending_totp(),
        totp_confirmed: account.has_confirmed_totp(),
        email_otp_enabled: account.has_email_otp_enabled(),
        passkeys_count,
        recovery_codes_remaining: account.remaining_recovery_codes_count(),
        trusted_devices_count,
    })
}
