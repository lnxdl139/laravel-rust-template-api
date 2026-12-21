use crate::config::mfa::MfaSettings;
use crate::enums::MfaMethod;
use crate::exceptions::{ApiException, MfaException};
use crate::models::{Account, MfaChallengeRecord};

pub async fn run(challenge: &MfaChallengeRecord, account: &Account, method: MfaMethod) -> Result<(), ApiException> {
    let cfg = laravel::config();
    let settings = cfg.section::<MfaSettings>();

    if !challenge.is_usable() {
        return Err(MfaException::challenge_expired());
    }

    if challenge.has_reached_max_attempts(settings.max_attempts) {
        return Err(MfaException::too_many_attempts());
    }

    let methods = account
        .available_mfa_methods()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if !methods.contains(&method) {
        return Err(MfaException::method_not_available());
    }

    Ok(())
}
