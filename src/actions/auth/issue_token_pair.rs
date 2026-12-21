use laravel::model::create;
use laravel::time::{Timestamp, ToSpan};

use crate::config::auth::AuthSettings;
use crate::data::TokenPairData;
use crate::enums::TokenAbility;
use crate::models::{Account, PersonalAccessToken};

pub async fn run(
    account: &Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<TokenPairData> {
    let cfg = laravel::config();
    let settings = cfg.section::<AuthSettings>();
    let now = laravel::now().timestamp();
    let access_expires_at = now + (settings.access_token_ttl_minutes().cast_signed()).minutes();
    let refresh_expires_at = now + (settings.refresh_token_ttl_minutes().cast_signed()).minutes();

    let (refresh_row, plain_refresh) = create_token_row(
        account,
        device_name,
        TokenAbility::RefreshToken,
        refresh_expires_at,
        None,
        ip_address,
        user_agent,
    )
    .await?;

    let (_, plain_access) = create_token_row(
        account,
        device_name,
        TokenAbility::AccessApi,
        access_expires_at,
        Some(refresh_row.id),
        ip_address,
        user_agent,
    )
    .await?;

    Ok(TokenPairData {
        access_token: plain_access,
        access_token_expires_at: access_expires_at,
        refresh_token: plain_refresh,
        refresh_token_expires_at: refresh_expires_at,
    })
}

async fn create_token_row(
    account: &Account,
    name: &str,
    ability: TokenAbility,
    expires_at: Timestamp,
    refresh_token_id: Option<u64>,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<(PersonalAccessToken, String)> {
    let secret = laravel::str::random(40);
    let token_hash = PersonalAccessToken::hash_token(&secret);

    let row = create!(PersonalAccessToken {
        tokenable_type: account.morph_type().to_owned(),
        tokenable_id: account.id(),
        name: name.to_owned(),
        token: token_hash,
        abilities: Some(ability.json_array()),
        refresh_token_id: refresh_token_id,
        ip_address: ip_address.map(str::to_owned),
        user_agent: user_agent.map(str::to_owned),
        expires_at: Some(expires_at),
    })
    .await?;

    let plain = format!("{}|{}", row.id, secret);
    Ok((row, plain))
}
