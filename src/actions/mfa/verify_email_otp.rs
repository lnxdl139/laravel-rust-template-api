use laravel::model::update;
use subtle::ConstantTimeEq;

use crate::models::{EmailOtp, MfaChallengeRecord};

pub async fn run(challenge: &MfaChallengeRecord, code: &str) -> laravel::Result<bool> {
    let now = laravel::now().timestamp();
    let expected_hash = EmailOtp::hash_code(code.trim());

    let Some(mut otp) = EmailOtp::query()
        .filter(
            EmailOtp::mfa_challenge_id.eq(challenge.id) & EmailOtp::used_at.is_null() & EmailOtp::expires_at.gt(now),
        )
        .order_by(EmailOtp::id.desc())
        .lock_for_update()
        .first()
        .await?
    else {
        return Ok(false);
    };

    if !bool::from(otp.code_hash.as_bytes().ct_eq(expected_hash.as_bytes())) {
        return Ok(false);
    }

    update!(otp { used_at: Some(now) }).await?;
    Ok(true)
}
