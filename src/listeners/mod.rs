use laravel::event::{Event, listener};
use laravel::mail;

use crate::enums::{AuthGuard, MfaAlertType, QueuePriority};
use crate::events::{
    MfaDisabledEvent, MfaEnabledEvent, RecoveryCodeUsedEvent, UserLoggedOutEverywhereEvent, UserPasswordChangedEvent,
    UserRegistered,
};
use crate::mail::{MfaAlertMail, VerifyEmailMail};
use crate::models::{Account, MfaChallengeRecord, TrustedDevice};

async fn invalidate_and_revoke_devices(guard: AuthGuard, account_id: u64) -> laravel::Result<()> {
    let morph = guard.morph_type();

    MfaChallengeRecord::query()
        .filter(
            MfaChallengeRecord::authenticatable_type.eq(morph)
                & MfaChallengeRecord::authenticatable_id.eq(account_id)
                & MfaChallengeRecord::consumed_at.is_null(),
        )
        .delete()
        .await?;

    TrustedDevice::query()
        .filter(TrustedDevice::authenticatable_type.eq(morph) & TrustedDevice::authenticatable_id.eq(account_id))
        .delete()
        .await?;

    Ok(())
}

#[listener]
pub async fn send_verification_email_on_registered(event: Event<UserRegistered>) -> laravel::Result<()> {
    let (verification_url, expire_minutes) = VerifyEmailMail::build_url(event.user_id, &event.email)?;

    mail::to((&event.email, &event.name))
        .queue(VerifyEmailMail {
            locale: event.locale,
            verification_url,
            expire_minutes,
        })
        .on_queue(QueuePriority::Default.as_str())
        .await?;

    Ok(())
}

#[listener]
pub async fn handle_password_changed(event: Event<UserPasswordChangedEvent>) -> laravel::Result<()> {
    invalidate_and_revoke_devices(event.guard, event.account_id).await
}

#[listener]
pub async fn handle_logged_out_everywhere(event: Event<UserLoggedOutEverywhereEvent>) -> laravel::Result<()> {
    invalidate_and_revoke_devices(event.guard, event.account_id).await
}

#[listener]
pub async fn handle_mfa_enabled(event: Event<MfaEnabledEvent>) -> laravel::Result<()> {
    mail::to((&event.email, &event.name))
        .queue(MfaAlertMail {
            locale: event.locale,
            alert_type: MfaAlertType::MethodEnabled,
            method: Some(event.method),
        })
        .on_queue(QueuePriority::High.as_str())
        .await?;

    Ok(())
}

#[listener]
pub async fn handle_mfa_disabled(event: Event<MfaDisabledEvent>) -> laravel::Result<()> {
    if let Some(account) = Account::find_by_guard_and_id(event.guard, event.account_id).await?
        && !account.has_mfa_enabled().await?
    {
        account.revoke_trusted_devices().await?;
    }

    mail::to((&event.email, &event.name))
        .queue(MfaAlertMail {
            locale: event.locale,
            alert_type: MfaAlertType::MethodDisabled,
            method: Some(event.method),
        })
        .on_queue(QueuePriority::High.as_str())
        .await?;

    Ok(())
}

#[listener]
pub async fn handle_recovery_code_used(event: Event<RecoveryCodeUsedEvent>) -> laravel::Result<()> {
    mail::to((&event.email, &event.name))
        .queue(MfaAlertMail {
            locale: event.locale,
            alert_type: MfaAlertType::RecoveryCodeUsed,
            method: None,
        })
        .on_queue(QueuePriority::High.as_str())
        .await?;

    Ok(())
}
