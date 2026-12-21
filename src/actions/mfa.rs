use laravel::mail;
use laravel::model::{create, update};
use laravel::time::ToSpan;
use subtle::ConstantTimeEq;

use crate::actions::auth::sign_in_account;
use crate::config::mfa::MfaSettings;
use crate::data::{MfaChallenge, MfaLoginResultData, MfaStatusData, RecoveryCodesData, TotpSetupData};
use crate::enums::{AuthGuard, MfaMethod, QueuePriority};
use crate::events::{MfaDisabledEvent, MfaEnabledEvent, RecoveryCodeUsedEvent};
use crate::exceptions::{ApiException, MfaException};
use crate::lang::Locale;
use crate::mail::EmailOtpMail;
use crate::models::{Account, EmailOtp, MfaChallengeRecord, TrustedDevice};
use crate::support::http::truncate_user_agent;
use crate::support::totp::{
    generate_numeric_otp, generate_recovery_codes, generate_totp_secret, provisioning_uri, qr_svg,
    verify_totp_with_replay_guard,
};
// Passkeys are managed by the laravel-rust-passkeys crate; MFA challenges cover TOTP, email OTP, and recovery codes.

pub async fn challenge_gate(
    account: &Account,
    trusted_device_token: Option<&str>,
) -> laravel::Result<Option<MfaChallenge>> {
    let methods = account.available_mfa_methods().await?;
    if methods.is_empty() {
        return Ok(None);
    }

    if let Some(token) = trusted_device_token.filter(|t| !t.trim().is_empty())
        && touch_trusted_device(account, token).await?
    {
        return Ok(None);
    }

    let challenge = create_mfa_challenge(account, &methods).await?;
    Ok(Some(challenge))
}

async fn touch_trusted_device(account: &Account, plain_token: &str) -> laravel::Result<bool> {
    let hash = TrustedDevice::hash_token(plain_token);
    let now = laravel::now().timestamp();

    let Some(mut device) = TrustedDevice::query()
        .filter(
            TrustedDevice::authenticatable_type.eq(account.morph_type())
                & TrustedDevice::authenticatable_id.eq(account.id())
                & TrustedDevice::token_hash.eq(&hash)
                & TrustedDevice::expires_at.gt(now),
        )
        .first()
        .await?
    else {
        return Ok(false);
    };

    if !bool::from(device.token_hash.as_bytes().ct_eq(hash.as_bytes())) {
        return Ok(false);
    }

    update!(device {
        last_used_at: Some(now)
    })
    .await?;
    Ok(true)
}

pub async fn create_mfa_challenge(account: &Account, methods: &[MfaMethod]) -> laravel::Result<MfaChallenge> {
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

pub async fn find_challenge_for_guard(
    guard: AuthGuard,
    plain_token: &str,
) -> Result<(MfaChallengeRecord, Account), ApiException> {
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

pub async fn ensure_challenge_open(
    challenge: &MfaChallengeRecord,
    account: &Account,
    method: MfaMethod,
) -> Result<(), ApiException> {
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

pub async fn reserve_attempt(
    challenge: &mut MfaChallengeRecord,
    account: &Account,
    method: MfaMethod,
) -> Result<(), ApiException> {
    ensure_challenge_open(challenge, account, method).await?;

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

pub async fn lock_challenge(
    guard: AuthGuard,
    challenge_id: u64,
) -> Result<(MfaChallengeRecord, Account), ApiException> {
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

#[allow(clippy::too_many_arguments)]
pub async fn verify_and_complete_challenge(
    guard: AuthGuard,
    challenge_id: u64,
    method: MfaMethod,
    code: &str,
    device_name: &str,
    remember_device: bool,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
    locale: Locale,
) -> Result<MfaLoginResultData, ApiException> {
    let (mut locked_challenge, mut account) = lock_challenge(guard, challenge_id).await?;

    let ok = match method {
        MfaMethod::Totp => verify_totp_code(&account, code)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?,
        MfaMethod::Email => verify_email_otp(&locked_challenge, code)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?,
        MfaMethod::RecoveryCode => consume_recovery_code(&mut account, code, locale)
            .await
            .map_err(|_| ApiException::localized("server.error", 500))?,
    };

    if !ok {
        return Err(MfaException::invalid_code());
    }

    complete_challenge(
        &mut locked_challenge,
        &mut account,
        device_name,
        remember_device,
        ip_address,
        user_agent,
    )
    .await
}

pub async fn complete_challenge(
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

    let token_pair = sign_in_account(account, device_name, ip_address, user_agent)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let device_token = if remember_device {
        Some(
            issue_trusted_device(account, device_name, ip_address, user_agent)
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

pub async fn send_email_otp(
    challenge: &MfaChallengeRecord,
    account: &Account,
    locale: Locale,
) -> Result<(), ApiException> {
    ensure_challenge_open(challenge, account, MfaMethod::Email).await?;

    let cfg = laravel::config();
    let settings = cfg.section::<MfaSettings>();
    let ttl_minutes = settings.email_otp_ttl_minutes();
    let code = generate_numeric_otp(MfaSettings::EMAIL_OTP_DIGITS);
    let now = laravel::now();

    EmailOtp::query()
        .filter(EmailOtp::mfa_challenge_id.eq(challenge.id) & EmailOtp::used_at.is_null())
        .delete()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let _otp = create!(EmailOtp {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        mfa_challenge_id: challenge.id,
        code_hash: EmailOtp::hash_code(&code),
        expires_at: (now + ttl_minutes.minutes()).timestamp(),
    })
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    mail::to(account)
        .queue(EmailOtpMail {
            locale,
            code,
            ttl_minutes: ttl_minutes as u64,
        })
        .on_queue(QueuePriority::High.as_str())
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn verify_email_otp(challenge: &MfaChallengeRecord, code: &str) -> laravel::Result<bool> {
    let now = laravel::now().timestamp();
    let expected_hash = EmailOtp::hash_code(code.trim());

    let Some(mut otp) = EmailOtp::query()
        .filter(
            EmailOtp::mfa_challenge_id.eq(challenge.id) & EmailOtp::used_at.is_null() & EmailOtp::expires_at.gt(now),
        )
        .order_by(EmailOtp::id.desc())
        .lock_for_update()
        .first()
        .await?
    else {
        return Ok(false);
    };

    if !bool::from(otp.code_hash.as_bytes().ct_eq(expected_hash.as_bytes())) {
        return Ok(false);
    }

    update!(otp { used_at: Some(now) }).await?;
    Ok(true)
}

pub async fn enable_email_otp(account: &mut Account, locale: Locale) -> Result<(), ApiException> {
    if account.has_email_otp_enabled() {
        return Err(MfaException::email_otp_already_enabled());
    }

    if account
        .has_strong_mfa_factor()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?
    {
        return Err(MfaException::email_otp_not_allowed_with_strong_factor());
    }

    account
        .set_email_otp_enabled(true)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    MfaEnabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Email,
        locale,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn disable_email_otp(account: &mut Account, locale: Locale) -> Result<(), ApiException> {
    if !account.has_email_otp_enabled() {
        return Err(MfaException::email_otp_not_enabled());
    }

    account
        .set_email_otp_enabled(false)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    MfaDisabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Email,
        locale,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn retire_email_otp(account: &mut Account, locale: Locale) -> laravel::Result<bool> {
    if !account.has_email_otp_enabled() || !account.has_strong_mfa_factor().await? {
        return Ok(false);
    }

    account.set_email_otp_enabled(false).await?;

    MfaDisabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Email,
        locale,
    }
    .dispatch()
    .await?;

    Ok(true)
}

pub async fn enable_totp(account: &mut Account) -> Result<TotpSetupData, ApiException> {
    if account.has_confirmed_totp() {
        return Err(MfaException::totp_already_enabled());
    }

    let secret = generate_totp_secret();
    let recovery_codes = generate_recovery_codes();

    account
        .enable_totp(secret.clone(), recovery_codes)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let issuer = &laravel::config().app.name;
    let otpauth_url = provisioning_uri(issuer, account.email(), &secret);
    let qr_code_svg = qr_svg(&otpauth_url);

    Ok(TotpSetupData {
        secret,
        otpauth_url,
        qr_code_svg,
    })
}

pub async fn confirm_totp(
    account: &mut Account,
    code: &str,
    locale: Locale,
) -> Result<(Vec<String>, bool), ApiException> {
    if account.has_confirmed_totp() {
        return Err(MfaException::totp_already_enabled());
    }

    if !account.has_pending_totp() {
        return Err(MfaException::totp_not_pending());
    }

    let ok = verify_totp_code(account, code)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if !ok {
        return Err(MfaException::invalid_code());
    }

    account
        .confirm_totp()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    let email_otp_disabled = retire_email_otp(account, locale)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    MfaEnabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Totp,
        locale,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok((account.recovery_codes(), email_otp_disabled))
}

pub async fn disable_totp(account: &mut Account, locale: Locale) -> Result<(), ApiException> {
    if !account.has_confirmed_totp() {
        return Err(MfaException::totp_not_enabled());
    }

    account
        .disable_totp()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    MfaDisabledEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        method: MfaMethod::Totp,
        locale,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}

pub async fn verify_totp_code(account: &Account, code: &str) -> laravel::Result<bool> {
    let Some(secret) = account.two_factor_secret() else {
        return Ok(false);
    };
    verify_totp_with_replay_guard(account.morph_type(), account.id(), secret.as_str(), code).await
}

pub async fn regenerate_recovery_codes(account: &mut Account) -> Result<RecoveryCodesData, ApiException> {
    if !account.has_confirmed_totp() {
        return Err(MfaException::totp_not_enabled());
    }

    let codes = generate_recovery_codes();
    account
        .set_recovery_codes(codes.clone())
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(RecoveryCodesData { codes })
}

pub async fn consume_recovery_code(account: &mut Account, code: &str, locale: Locale) -> laravel::Result<bool> {
    let Some(mut locked) = account.lock_for_update().await? else {
        return Ok(false);
    };

    if !locked.has_confirmed_totp() {
        return Ok(false);
    }

    let mut codes = locked.recovery_codes();
    let mut matched_idx = None;
    for (idx, stored) in codes.iter().enumerate() {
        if bool::from(stored.as_bytes().ct_eq(code.as_bytes())) {
            matched_idx = Some(idx);
        }
    }

    let Some(idx) = matched_idx else {
        return Ok(false);
    };

    codes.remove(idx);
    locked.set_recovery_codes(codes.clone()).await?;
    *account = locked;

    RecoveryCodeUsedEvent {
        guard: account.guard(),
        account_id: account.id(),
        email: account.email().to_owned(),
        name: account.name().to_owned(),
        remaining: codes.len(),
        locale,
    }
    .dispatch()
    .await?;

    Ok(true)
}

pub async fn issue_trusted_device(
    account: &Account,
    device_name: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> laravel::Result<String> {
    let cfg = laravel::config();
    let settings = cfg.section::<MfaSettings>();
    let plain_token = laravel::str::random(64);
    let now = laravel::now().timestamp();
    let expires_at = now + settings.trusted_device_days.days();
    let truncated_ua = truncate_user_agent(user_agent);

    let _device = create!(TrustedDevice {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        token_hash: TrustedDevice::hash_token(&plain_token),
        name: device_name.to_owned(),
        ip_address: ip_address.map(str::to_owned),
        user_agent: truncated_ua,
        last_used_at: Some(now),
        expires_at: expires_at,
    })
    .await?;

    Ok(plain_token)
}

pub async fn get_mfa_status(account: &Account) -> laravel::Result<MfaStatusData> {
    let methods = account.available_mfa_methods().await?;
    let enabled = account.has_mfa_enabled().await?;
    let passkeys_count = account.passkeys_count().await?;
    let trusted_devices_count = account.active_trusted_devices_count().await?;

    Ok(MfaStatusData {
        enabled,
        methods: methods.into_iter().map(|m| m.as_str().to_owned()).collect(),
        totp_enabled: account.has_confirmed_totp() || account.has_pending_totp(),
        totp_confirmed: account.has_confirmed_totp(),
        email_otp_enabled: account.has_email_otp_enabled(),
        passkeys_count,
        recovery_codes_remaining: account.remaining_recovery_codes_count(),
        trusted_devices_count,
    })
}

pub async fn wipe_mfa_factors(account: &mut Account) -> laravel::Result<()> {
    account.disable_totp().await?;
    account.set_email_otp_enabled(false).await?;
    account.delete_passkeys().await?;
    account.revoke_trusted_devices().await?;
    account.invalidate_mfa_challenges().await?;
    Ok(())
}
