#![allow(dead_code)]

use app::models::{Account, EmailOtp, MfaChallengeRecord, TrustedDevice};
use app::support::totp::totp_code_at;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

pub const TOTP_PERIOD_SECS: u64 = 30;

fn step_now() -> u64 {
    u64::try_from(laravel::now().timestamp().as_second().max(0)).unwrap_or(0) / TOTP_PERIOD_SECS
}

pub fn current_code(secret: &str) -> String {
    totp_code_at(secret, step_now()).expect("valid totp secret")
}

/// A code in the next timestep, accepted by verification without replaying a just-used code.
pub fn next_code(secret: &str) -> String {
    totp_code_at(secret, step_now() + 1).expect("valid totp secret")
}

pub async fn enroll_totp(app: &Application, token: &str, account_base: &str, password: &str) -> (String, Vec<String>) {
    let setup = app
        .post(format!("{account_base}/mfa/totp"))
        .token(token)
        .json(json!({ "password": password }))
        .await;
    setup.assert_ok();

    let secret = setup.json()["data"]["secret"].as_str().expect("totp secret").to_owned();

    let confirm = app
        .post(format!("{account_base}/mfa/totp/confirm"))
        .token(token)
        .json(json!({ "code": current_code(&secret) }))
        .await;
    confirm.assert_ok();

    let codes = confirm.json()["data"]["recovery_codes"]
        .as_array()
        .expect("recovery codes")
        .iter()
        .map(|value| value.as_str().expect("recovery code string").to_owned())
        .collect();

    (secret, codes)
}

pub async fn enable_email_otp(app: &Application, token: &str, account_base: &str, password: &str) {
    app.post(format!("{account_base}/mfa/email"))
        .token(token)
        .json(json!({ "password": password }))
        .await
        .assert_no_content();
}

pub async fn create_challenge(account: &Account) -> (String, MfaChallengeRecord) {
    let plain = laravel::str::random(64);
    let record = create!(MfaChallengeRecord {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        token_hash: MfaChallengeRecord::hash_token(&plain),
        expires_at: (laravel::now() + 10.minutes()).timestamp(),
    })
    .await
    .expect("create mfa challenge");

    (plain, record)
}

pub async fn create_email_otp(challenge_id: u64, account: &Account, code: &str) -> EmailOtp {
    create!(EmailOtp {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        mfa_challenge_id: challenge_id,
        code_hash: EmailOtp::hash_code(code),
        expires_at: (laravel::now() + 10.minutes()).timestamp(),
    })
    .await
    .expect("create email otp")
}

pub async fn create_trusted_device(account: &Account, name: &str) -> TrustedDevice {
    let plain = laravel::str::random(64);
    create!(TrustedDevice {
        authenticatable_type: account.morph_type().to_owned(),
        authenticatable_id: account.id(),
        token_hash: TrustedDevice::hash_token(&plain),
        name: name.to_owned(),
        expires_at: (laravel::now() + 30.days()).timestamp(),
    })
    .await
    .expect("create trusted device")
}
