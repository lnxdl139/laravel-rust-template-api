use laravel::model::create;
use laravel::time::ToSpan;

use crate::config::mfa::MfaSettings;
use crate::models::{Account, TrustedDevice};
use crate::support::http::truncate_user_agent;

pub async fn run(
    account: &Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<String> {
    let cfg = laravel::config();
    let settings = cfg.section::<MfaSettings>();
    let plain_token = laravel::str::random(64);
    let now = laravel::now().timestamp();
    let expires_at = now + settings.trusted_device_days.days();
    let truncated_ua = truncate_user_agent(user_agent);

    let _device = create!(TrustedDevice {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        token_hash: TrustedDevice::hash_token(&plain_token),
        name: device_name.to_owned(),
        ip_address: ip_address.map(str::to_owned),
        user_agent: truncated_ua,
        last_used_at: Some(now),
        expires_at: expires_at,
    })
    .await?;

    Ok(plain_token)
}
