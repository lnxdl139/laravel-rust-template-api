use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::tokens::user_access_token;

#[laravel::test]
async fn invalid_login_returns_401_with_error_envelope(app: Application) {
    let response = app
        .post("/api/auth/login")
        .json(json!({ "email": "nobody@example.com", "password": "password" }))
        .await;
    response
        .assert_unauthorized()
        .assert_json_path("code", "auth.invalid_credentials");
}

#[laravel::test]
async fn suspended_user_login_is_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;
    let response = app
        .post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    response
        .assert_forbidden()
        .assert_json_path("code", "auth.account_disabled");

    Ok(())
}

#[laravel::test]
async fn login_validation_requires_email_and_password(app: Application) {
    let response = app.post("/api/auth/login").json(json!({})).await;
    response.assert_unprocessable().assert_invalid(&["email", "password"]);
}

#[laravel::test]
async fn forgot_password_with_valid_email_returns_202(app: Application) {
    let response = app
        .post("/api/auth/password/forgot")
        .json(json!({ "email": "someone@example.com" }))
        .await;
    response.assert_accepted();
}

#[laravel::test]
async fn forgot_password_with_invalid_email_returns_422(app: Application) {
    let response = app
        .post("/api/auth/password/forgot")
        .json(json!({ "email": "not-an-email" }))
        .await;
    response.assert_unprocessable();
}

#[laravel::test]
async fn reset_password_with_unknown_token_returns_400(app: Application) {
    let response = app
        .post("/api/auth/password/reset")
        .json(json!({
            "email": "someone@example.com",
            "token": "unknown-token",
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await;
    response
        .assert_bad_request()
        .assert_json_path("code", "auth.invalid_reset_token");
}

#[laravel::test]
async fn refresh_with_invalid_token_returns_401(app: Application) {
    let response = app.post("/api/auth/refresh").token("999999|secret").await;
    response
        .assert_unauthorized()
        .assert_json_path("code", "auth.unauthenticated");
}

#[laravel::test]
async fn logout_requires_authentication(app: Application) {
    let response = app.post("/api/auth/logout").await;
    response.assert_unauthorized();
}

#[laravel::test]
async fn logout_with_valid_token_returns_204(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;
    app.post("/api/auth/logout").token(&bearer).await.assert_no_content();
    Ok(())
}

#[laravel::test]
async fn resend_verification_requires_authentication(app: Application) {
    let response = app.post("/api/auth/email/resend").await;
    response.assert_unauthorized();
}
