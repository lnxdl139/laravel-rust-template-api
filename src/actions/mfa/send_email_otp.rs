use laravel::mail;
use laravel::model::create;
use laravel::time::ToSpan;

use crate::actions::mfa::ensure_challenge_open;
use crate::config::mfa::MfaSettings;
use crate::enums::{MfaMethod, QueuePriority};
use crate::exceptions::ApiException;
use crate::lang::Locale;
use crate::mail::EmailOtpMail;
use crate::models::{Account, EmailOtp, MfaChallengeRecord};
use crate::support::totp::generate_numeric_otp;

pub async fn run(challenge: &MfaChallengeRecord, account: &Account, locale: Locale) -> Result<(), ApiException> {
    ensure_challenge_open::run(challenge, account, MfaMethod::Email).await?;

    let cfg = laravel::config();
    let settings = cfg.section::<MfaSettings>();
    let ttl_minutes = settings.email_otp_ttl_minutes();
    let code = generate_numeric_otp(MfaSettings::EMAIL_OTP_DIGITS);
    let now = laravel::now();

    EmailOtp::query()
        .filter(EmailOtp::mfa_challenge_id.eq(challenge.id) & EmailOtp::used_at.is_null())
        .delete()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let _otp = create!(EmailOtp {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        mfa_challenge_id: challenge.id,
        code_hash: EmailOtp::hash_code(&code),
        expires_at: (now + ttl_minutes.minutes()).timestamp(),
    })
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    mail::to(account)
        .queue(EmailOtpMail {
            locale,
            code,
            ttl_minutes: ttl_minutes as u64,
        })
        .on_queue(QueuePriority::High.as_str())
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}
