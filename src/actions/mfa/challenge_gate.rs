use laravel::model::update;
use subtle::ConstantTimeEq;

use crate::actions::mfa::create_mfa_challenge;
use crate::data::MfaChallenge;
use crate::models::{Account, TrustedDevice};

pub async fn run(account: &Account, trusted_device_token: Option<&str>) -> laravel::Result<Option<MfaChallenge>> {
    let methods = account.available_mfa_methods().await?;
    if methods.is_empty() {
        return Ok(None);
    }

    if let Some(token) = trusted_device_token.filter(|t| !t.trim().is_empty())
        && touch_trusted_device(account, token).await?
    {
        return Ok(None);
    }

    let challenge = create_mfa_challenge::run(account, &methods).await?;
    Ok(Some(challenge))
}

async fn touch_trusted_device(account: &Account, plain_token: &str) -> laravel::Result<bool> {
    let hash = TrustedDevice::hash_token(plain_token);
    let now = laravel::now().timestamp();

    let Some(mut device) = TrustedDevice::query()
        .filter(
            TrustedDevice::authenticatable_type.eq(account.morph_type())
                & TrustedDevice::authenticatable_id.eq(account.id())
                & TrustedDevice::token_hash.eq(&hash)
                & TrustedDevice::expires_at.gt(now),
        )
        .first()
        .await?
    else {
        return Ok(false);
    };

    if !bool::from(device.token_hash.as_bytes().ct_eq(hash.as_bytes())) {
        return Ok(false);
    }

    update!(device {
        last_used_at: Some(now)
    })
    .await?;
    Ok(true)
}
