mod inspire;
pub mod make_package;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::models::{EmailOtp, MfaChallengeRecord, PersonalAccessToken, TrustedDevice};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(prune_expired_mfa_records)
        .name("prune-expired-mfa-records")
        .daily()
        .on_one_runner();
    schedule
        .call(prune_expired_tokens)
        .name("prune-expired-tokens")
        .daily()
        .on_one_runner();
}

pub async fn prune_expired_mfa_records() -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    MfaChallengeRecord::query()
        .filter(MfaChallengeRecord::expires_at.lt(now))
        .delete()
        .await?;

    EmailOtp::query().filter(EmailOtp::expires_at.lt(now)).delete().await?;

    TrustedDevice::query()
        .filter(TrustedDevice::expires_at.lt(now))
        .delete()
        .await?;

    Ok(())
}

pub async fn prune_expired_tokens() -> laravel::Result<()> {
    let cutoff = (laravel::now() - 24.hours()).timestamp();

    PersonalAccessToken::query()
        .filter(PersonalAccessToken::expires_at.is_not_null() & PersonalAccessToken::expires_at.lt(cutoff))
        .delete()
        .await?;

    Ok(())
}
