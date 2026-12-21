use crate::enums::AuthGuard;
use crate::exceptions::{ApiException, MfaException};
use crate::models::{Account, MfaChallengeRecord};

pub async fn run(guard: AuthGuard, challenge_id: u64) -> Result<(MfaChallengeRecord, Account), ApiException> {
    let challenge = MfaChallengeRecord::query()
        .filter(
            MfaChallengeRecord::id.eq(challenge_id) & MfaChallengeRecord::authenticatable_type.eq(guard.morph_type()),
        )
        .lock_for_update()
        .first()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
        .ok_or_else(MfaException::challenge_expired)?;

    if !challenge.is_usable() {
        return Err(MfaException::challenge_expired());
    }

    let account = Account::find_by_guard_and_id(guard, challenge.authenticatable_id)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
        .ok_or_else(MfaException::challenge_expired)?;

    Ok((challenge, account))
}
