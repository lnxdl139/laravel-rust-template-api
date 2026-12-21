use crate::enums::AuthGuard;
use crate::exceptions::{ApiException, MfaException, OrServerError};
use crate::models::{Account, MfaChallengeRecord};

pub async fn run(guard: AuthGuard, plain_token: &str) -> Result<(MfaChallengeRecord, Account), ApiException> {
    let hash = MfaChallengeRecord::hash_token(plain_token);
    let challenge = MfaChallengeRecord::query()
        .filter(
            MfaChallengeRecord::token_hash.eq(&hash) & MfaChallengeRecord::authenticatable_type.eq(guard.morph_type()),
        )
        .first()
        .await
        .or_500()?
        .ok_or_else(MfaException::challenge_expired)?;

    let account = Account::find_by_guard_and_id(guard, challenge.authenticatable_id)
        .await
        .or_500()?
        .ok_or_else(MfaException::challenge_expired)?;

    Ok((challenge, account))
}
