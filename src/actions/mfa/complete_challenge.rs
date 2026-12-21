use laravel::model::update;

use crate::actions::auth::sign_in_account;
use crate::actions::mfa::issue_trusted_device;
use crate::data::MfaLoginResultData;
use crate::exceptions::{ApiException, MfaException};
use crate::models::{Account, MfaChallengeRecord};

pub async fn run(
    locked_challenge: &mut MfaChallengeRecord,
    account: &mut Account,
    device_name: &str,
    remember_device: bool,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<MfaLoginResultData, ApiException> {
    if !locked_challenge.is_usable() {
        return Err(MfaException::challenge_expired());
    }

    let now = laravel::now().timestamp();
    update!(locked_challenge { consumed_at: Some(now) })
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let token_pair = sign_in_account::run(account, device_name, ip_address, user_agent)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let device_token = if remember_device {
        Some(
            issue_trusted_device::run(account, device_name, ip_address, user_agent)
                .await
                .map_err(|_| ApiException::localized("server.error", 500))?,
        )
    } else {
        None
    };

    Ok(MfaLoginResultData {
        token_pair,
        device_token,
    })
}
