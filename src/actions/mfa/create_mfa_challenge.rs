use laravel::model::create;
use laravel::time::ToSpan;

use crate::config::mfa::MfaSettings;
use crate::data::MfaChallenge;
use crate::enums::MfaMethod;
use crate::models::{Account, MfaChallengeRecord};

pub async fn run(account: &Account, methods: &[MfaMethod]) -> laravel::Result<MfaChallenge> {
    let cfg = laravel::config();
    let settings = cfg.section::<MfaSettings>();
    let plain_token = laravel::str::random(64);
    let expires_at = (laravel::now() + settings.challenge_ttl_minutes().minutes()).timestamp();

    let _record = create!(MfaChallengeRecord {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        token_hash: MfaChallengeRecord::hash_token(&plain_token),
        expires_at: expires_at,
    })
    .await?;

    Ok(MfaChallenge {
        challenge_token: plain_token,
        methods: methods.iter().map(|m| m.as_str().to_owned()).collect(),
        expires_at,
    })
}
