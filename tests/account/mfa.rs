use app::models::{Account, User};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::support::mfa;
use crate::support::requests::{assert_guest_unauthorized, send_as_token};
use crate::support::tokens::user_access_token;

const ACCOUNT_MFA_ROUTES: &[(&str, &str)] = &[
    ("GET", "/api/account/mfa"),
    ("POST", "/api/account/mfa/totp"),
    ("POST", "/api/account/mfa/totp/confirm"),
    ("DELETE", "/api/account/mfa/totp"),
    ("POST", "/api/account/mfa/email"),
    ("DELETE", "/api/account/mfa/email"),
    ("GET", "/api/account/mfa/recovery-codes"),
    ("POST", "/api/account/mfa/recovery-codes"),
    ("GET", "/api/account/trusted-devices"),
    ("DELETE", "/api/account/trusted-devices/1"),
];

#[laravel::test]
async fn account_mfa_routes_require_authentication_before_validation(app: Application) {
    for (method, path) in ACCOUNT_MFA_ROUTES {
        assert_guest_unauthorized(&app, method, path).await;
    }
}

#[laravel::test]
async fn account_mfa_routes_require_a_verified_email(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        email_verified_at: None::<Timestamp>
    })
    .await?;
    let bearer = user_access_token(&user).await;

    for (method, path) in ACCOUNT_MFA_ROUTES {
        let response = send_as_token(&app, method, path, &bearer).await;
        response
            .assert_forbidden()
            .assert_json_path("code", "auth.email_not_verified");
    }

    Ok(())
}

#[laravel::test]
async fn mfa_status_defaults_to_disabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.get("/api/account/mfa")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.enabled", false)
        .assert_json_path("data.totp_enabled", false)
        .assert_json_path("data.totp_confirmed", false)
        .assert_json_path("data.email_otp_enabled", false)
        .assert_json_path("data.methods", json!([]))
        .assert_json_path("data.passkeys_count", 0)
        .assert_json_path("data.recovery_codes_remaining", 0)
        .assert_json_path("data.trusted_devices_count", 0);

    Ok(())
}

#[laravel::test]
async fn totp_can_be_setup_confirmed_and_reported(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.post("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.post("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({ "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    let setup = app
        .post("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await;
    setup
        .assert_ok()
        .assert_json_path_where("data.secret", |secret: String| !secret.is_empty())
        .assert_json_path_where("data.otpauth_url", |url: String| url.starts_with("otpauth://totp/"))
        .assert_json_path_where("data.qr_code_svg", |svg: String| svg.contains("<svg"));

    let secret = setup.json()["data"]["secret"].as_str().expect("totp secret").to_owned();

    app.post("/api/account/mfa/totp/confirm")
        .token(&bearer)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["code"]);

    app.post("/api/account/mfa/totp/confirm")
        .token(&bearer)
        .json(json!({ "code": "123" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["code"]);

    app.post("/api/account/mfa/totp/confirm")
        .token(&bearer)
        .json(json!({ "code": "000000" }))
        .await
        .assert_bad_request()
        .assert_json_path("code", "mfa.invalid_code");

    let confirm = app
        .post("/api/account/mfa/totp/confirm")
        .token(&bearer)
        .json(json!({ "code": mfa::current_code(&secret) }))
        .await;
    confirm
        .assert_ok()
        .assert_json_path("data.remaining", 8)
        .assert_json_path_where("data.recovery_codes", |codes: Vec<String>| codes.len() == 8);

    app.post("/api/account/mfa/totp/confirm")
        .token(&bearer)
        .json(json!({ "code": "123456" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.totp_already_enabled");

    app.get("/api/account/mfa")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.enabled", true)
        .assert_json_path("data.totp_enabled", true)
        .assert_json_path("data.totp_confirmed", true)
        .assert_json_path("data.methods", json!(["totp", "recovery_code"]))
        .assert_json_path("data.recovery_codes_remaining", 8);

    app.post("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.totp_already_enabled");

    Ok(())
}

#[laravel::test]
async fn confirming_totp_without_pending_setup_conflicts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.post("/api/account/mfa/totp/confirm")
        .token(&bearer)
        .json(json!({ "code": "123456" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.totp_not_pending");

    Ok(())
}

#[laravel::test]
async fn totp_can_be_disabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.delete("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.totp_not_enabled");

    mfa::enroll_totp(&app, &bearer, "/api/account", "password").await;

    app.delete("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({ "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.delete("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_no_content();

    app.get("/api/account/mfa")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.enabled", false)
        .assert_json_path("data.totp_enabled", false)
        .assert_json_path("data.methods", json!([]));

    Ok(())
}

#[laravel::test]
async fn email_otp_can_be_enabled_and_disabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.post("/api/account/mfa/email")
        .token(&bearer)
        .json(json!({ "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.post("/api/account/mfa/email")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_no_content();

    app.post("/api/account/mfa/email")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.email_otp_already_enabled");

    app.get("/api/account/mfa")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.enabled", true)
        .assert_json_path("data.email_otp_enabled", true)
        .assert_json_path("data.methods", json!(["email"]));

    app.delete("/api/account/mfa/email")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_no_content();

    app.delete("/api/account/mfa/email")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.email_otp_not_enabled");

    app.get("/api/account/mfa")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.enabled", false)
        .assert_json_path("data.email_otp_enabled", false);

    Ok(())
}

#[laravel::test]
async fn email_otp_cannot_be_enabled_with_a_strong_factor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;
    mfa::enroll_totp(&app, &bearer, "/api/account", "password").await;

    app.post("/api/account/mfa/email")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.email_otp_not_allowed_with_strong_factor");

    Ok(())
}

#[laravel::test]
async fn confirming_totp_retires_email_otp(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;
    mfa::enable_email_otp(&app, &bearer, "/api/account", "password").await;

    let setup = app
        .post("/api/account/mfa/totp")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await;
    setup.assert_ok();
    let secret = setup.json()["data"]["secret"].as_str().expect("totp secret").to_owned();

    app.post("/api/account/mfa/totp/confirm")
        .token(&bearer)
        .json(json!({ "code": mfa::current_code(&secret) }))
        .await
        .assert_ok()
        .assert_json_path("meta.email_otp_disabled", true);

    app.get("/api/account/mfa")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.email_otp_enabled", false)
        .assert_json_path("data.methods", json!(["totp", "recovery_code"]));

    Ok(())
}

#[laravel::test]
async fn recovery_codes_require_totp_and_can_be_regenerated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.get("/api/account/mfa/recovery-codes")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.remaining", 0);

    app.post("/api/account/mfa/recovery-codes")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_conflict()
        .assert_json_path("code", "mfa.totp_not_enabled");

    mfa::enroll_totp(&app, &bearer, "/api/account", "password").await;

    app.get("/api/account/mfa/recovery-codes")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.remaining", 8);

    app.post("/api/account/mfa/recovery-codes")
        .token(&bearer)
        .json(json!({ "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.post("/api/account/mfa/recovery-codes")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_ok()
        .assert_json_path("data.remaining", 8)
        .assert_json_path_where("data.recovery_codes", |codes: Vec<String>| codes.len() == 8);

    Ok(())
}

#[laravel::test]
async fn trusted_devices_can_be_listed_and_only_deleted_by_their_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;
    let device = mfa::create_trusted_device(&Account::User(user.clone()), "Phone").await;

    let other = User::factory().create().await?;
    let other_device = mfa::create_trusted_device(&Account::User(other), "Laptop").await;

    app.get("/api/account/trusted-devices")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("meta.pagination.total", 1)
        .assert_json_path("data.0.id", device.id)
        .assert_json_path("data.0.name", "Phone");

    app.get("/api/account/trusted-devices?sort=unknown")
        .token(&bearer)
        .await
        .assert_unprocessable()
        .assert_invalid(&["sort"]);

    app.delete(format!("/api/account/trusted-devices/{}", other_device.id))
        .token(&bearer)
        .await
        .assert_not_found()
        .assert_json_path("code", "resource.not_found");

    app.delete(format!("/api/account/trusted-devices/{}", device.id))
        .token(&bearer)
        .await
        .assert_no_content();

    app.delete(format!("/api/account/trusted-devices/{}", device.id))
        .token(&bearer)
        .await
        .assert_not_found();

    app.get("/api/account/trusted-devices")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("meta.pagination.total", 0);

    Ok(())
}
