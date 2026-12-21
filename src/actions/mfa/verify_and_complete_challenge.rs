use crate::actions::mfa::{
    complete_challenge, consume_recovery_code, lock_challenge, verify_email_otp, verify_totp_code,
};
use crate::data::MfaLoginResultData;
use crate::enums::{AuthGuard, MfaMethod};
use crate::exceptions::{ApiException, MfaException};
use crate::lang::Locale;

#[allow(clippy::too_many_arguments)]
pub async fn run(
    guard: AuthGuard,
    challenge_id: u64,
    method: MfaMethod,
    code: &str,
    device_name: &str,
    remember_device: bool,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
    locale: Locale,
) -> Result<MfaLoginResultData, ApiException> {
    let (mut locked_challenge, mut account) = lock_challenge::run(guard, challenge_id).await?;

    let ok = match method {
        MfaMethod::Totp => verify_totp_code::run(&account, code)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?,
        MfaMethod::Email => verify_email_otp::run(&locked_challenge, code)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?,
        MfaMethod::RecoveryCode => consume_recovery_code::run(&mut account, code, locale)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?,
    };

    if !ok {
        return Err(MfaException::invalid_code());
    }

    complete_challenge::run(
        &mut locked_challenge,
        &mut account,
        device_name,
        remember_device,
        ip_address,
        user_agent,
    )
    .await
}
