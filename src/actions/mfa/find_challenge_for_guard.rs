use crate::enums::AuthGuard;
use crate::exceptions::{ApiException, MfaException};
use crate::models::{Account, MfaChallengeRecord};

pub async fn run(guard: AuthGuard, plain_token: &str) -> Result<(MfaChallengeRecord, Account), ApiException> {
    let hash = MfaChallengeRecord::hash_token(plain_token);
    let challenge = MfaChallengeRecord::query()
        .filter(
            MfaChallengeRecord::token_hash.eq(&hash) & MfaChallengeRecord::authenticatable_type.eq(guard.morph_type()),
        )
        .first()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
        .ok_or_else(MfaException::challenge_expired)?;

    let account = Account::find_by_guard_and_id(guard, challenge.authenticatable_id)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
        .ok_or_else(MfaException::challenge_expired)?;

    Ok((challenge, account))
}
