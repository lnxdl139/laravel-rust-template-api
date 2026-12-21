use crate::actions::mfa::ensure_challenge_open;
use crate::config::mfa::MfaSettings;
use crate::enums::MfaMethod;
use crate::exceptions::{ApiException, MfaException};
use crate::models::{Account, MfaChallengeRecord};

pub async fn run(challenge: &mut MfaChallengeRecord, account: &Account, method: MfaMethod) -> Result<(), ApiException> {
    ensure_challenge_open::run(challenge, account, method).await?;

    let cfg = laravel::config();
    let settings = cfg.section::<MfaSettings>();
    let now = laravel::now().timestamp();
    let max_attempts = settings.max_attempts;
    let id = challenge.id;

    // Atomic conditional update prevents parallel requests from bypassing max_attempts.
    let updated = laravel::db::query!(
        "UPDATE mfa_challenges SET attempts = attempts + 1, updated_at = {now}
         WHERE id = {id} AND attempts < {max_attempts} AND consumed_at IS NULL AND expires_at > {now}"
    )
    .update()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    if updated == 0 {
        let refreshed = MfaChallengeRecord::find(id)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?;
        return if refreshed.is_some_and(|c| c.is_usable()) {
            Err(MfaException::too_many_attempts())
        } else {
            Err(MfaException::challenge_expired())
        };
    }

    challenge.attempts += 1;
    Ok(())
}
