use app::models::{MfaChallengeRecord, User};
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::mfa::{enroll_totp, next_code};

#[laravel::test]
async fn recovery_code_cannot_be_consumed_twice_concurrently(app: Application) {
    let password = "password123";
    let user = User::factory().password(password).create().await.expect("create user");

    let token = app
        .post("/api/auth/login")
        .json(json!({ "email": user.email, "password": password }))
        .await
        .json()["data"]["access_token"]
        .as_str()
        .expect("access token")
        .to_owned();

    let (_secret, recovery_codes) = enroll_totp(&app, &token, "/api/account", password).await;
    let recovery_code = recovery_codes.first().expect("recovery code").clone();

    let login = app
        .post("/api/auth/login")
        .json(json!({ "email": user.email, "password": password }))
        .await;
    login.assert_ok();

    let challenge_token = login.json()["data"]["challenge_token"]
        .as_str()
        .expect("challenge token")
        .to_owned();

    let payload = json!({
        "challenge_token": challenge_token,
        "method": "recovery_code",
        "code": recovery_code,
    });

    let (first, second) = tokio::join!(
        app.post("/api/auth/mfa/verify").json(payload.clone()),
        app.post("/api/auth/mfa/verify").json(payload),
    );

    let statuses = [first.status().as_u16(), second.status().as_u16()];
    let success_count = statuses.iter().filter(|&&s| s == 200).count();
    let failure_count = statuses.iter().filter(|&&s| (400..500).contains(&s)).count();

    assert_eq!(
        success_count, 1,
        "exactly one concurrent recovery-code verification should succeed: {statuses:?}"
    );
    assert_eq!(
        failure_count, 1,
        "the other concurrent recovery-code verification must fail: {statuses:?}"
    );

    let refreshed = User::find(user.id).await.expect("query user").expect("user exists");
    assert_eq!(
        refreshed.recovery_codes().len(),
        recovery_codes.len() - 1,
        "recovery code must be removed only once"
    );
}

#[laravel::test]
async fn mfa_challenge_cannot_be_completed_twice_concurrently(app: Application) {
    let password = "password123";
    let user = User::factory().password(password).create().await.expect("create user");

    let token = app
        .post("/api/auth/login")
        .json(json!({ "email": user.email, "password": password }))
        .await
        .json()["data"]["access_token"]
        .as_str()
        .expect("access token")
        .to_owned();

    let (secret, _codes) = enroll_totp(&app, &token, "/api/account", password).await;

    let login = app
        .post("/api/auth/login")
        .json(json!({ "email": user.email, "password": password }))
        .await;
    login.assert_ok();

    let challenge_token = login.json()["data"]["challenge_token"]
        .as_str()
        .expect("challenge token")
        .to_owned();

    let code = next_code(&secret);
    let payload = json!({
        "challenge_token": challenge_token,
        "method": "totp",
        "code": code,
    });

    let (first, second) = tokio::join!(
        app.post("/api/auth/mfa/verify").json(payload.clone()),
        app.post("/api/auth/mfa/verify").json(payload),
    );

    let statuses = [first.status().as_u16(), second.status().as_u16()];
    let success_count = statuses.iter().filter(|&&s| s == 200).count();
    let failure_count = statuses.iter().filter(|&&s| (400..500).contains(&s)).count();

    assert_eq!(
        success_count, 1,
        "exactly one concurrent challenge completion should succeed: {statuses:?}"
    );
    assert_eq!(
        failure_count, 1,
        "the other concurrent challenge completion must fail: {statuses:?}"
    );

    // The challenge should no longer be usable after a successful completion.
    let challenge = MfaChallengeRecord::query()
        .first()
        .await
        .expect("query challenge")
        .expect("challenge row");
    assert!(
        challenge.consumed_at.is_some(),
        "completed challenge must be marked consumed"
    );
}
