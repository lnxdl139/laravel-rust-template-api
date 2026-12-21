use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::requests::assert_guest_unauthorized;
use crate::support::tokens::{expired_user_access_token, user_access_token, user_refresh_token};

fn token_id(token: &str) -> u64 {
    token
        .split_once('|')
        .expect("token has id and secret")
        .0
        .parse()
        .expect("token id")
}

async fn login(app: &Application, email: &str, password: &str) -> (String, String) {
    let response = app
        .post("/api/auth/login")
        .json(json!({ "email": email, "password": password }))
        .await;
    response.assert_ok();
    let body = response.json();
    (
        body["data"]["access_token"].as_str().expect("access token").to_owned(),
        body["data"]["refresh_token"]
            .as_str()
            .expect("refresh token")
            .to_owned(),
    )
}

#[laravel::test]
async fn authenticated_user_can_view_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.get("/api/account/profile")
        .token(&bearer)
        .await
        .assert_ok()
        .assert_json_path("data.id", user.id)
        .assert_json_path("data.email", &user.email);

    Ok(())
}

#[laravel::test]
async fn unauthenticated_user_cannot_view_profile(app: Application) {
    app.get("/api/account/profile").await.assert_unauthorized();
}

#[laravel::test]
async fn unauthenticated_user_cannot_update_profile(app: Application) {
    app.patch("/api/account/profile")
        .json(json!({ "name": "Updated Name" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn account_routes_authenticate_before_validation(app: Application) {
    assert_guest_unauthorized(&app, "GET", "/api/account/profile").await;
    assert_guest_unauthorized(&app, "PATCH", "/api/account/profile").await;
    assert_guest_unauthorized(&app, "DELETE", "/api/account").await;
    assert_guest_unauthorized(&app, "DELETE", "/api/account/email/pending").await;
    assert_guest_unauthorized(&app, "PUT", "/api/account/password").await;
    assert_guest_unauthorized(&app, "GET", "/api/account/sessions").await;
    assert_guest_unauthorized(&app, "DELETE", "/api/account/sessions/1").await;
}

#[laravel::test]
async fn invalid_expired_and_wrong_ability_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/account/profile")
        .header("authorization", "Bearer not-a-token")
        .await
        .assert_unauthorized();
    app.get("/api/account/profile")
        .header("authorization", "Bearer 999999|secret")
        .await
        .assert_unauthorized();

    let refresh = user_refresh_token(&user).await;
    app.get("/api/account/profile")
        .token(&refresh)
        .await
        .assert_unauthorized();

    let expired = expired_user_access_token(&user).await;
    app.get("/api/account/profile")
        .token(&expired)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn suspended_user_token_is_forbidden_with_account_disabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;
    let bearer = user_access_token(&user).await;

    app.get("/api/account/profile")
        .token(&bearer)
        .await
        .assert_forbidden()
        .assert_json_path("code", "auth.account_disabled")
        .assert_json_path("errors", json!({}));

    Ok(())
}

#[laravel::test]
async fn user_can_update_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({ "name": "Updated Name" }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Updated Name");

    Ok(())
}

#[laravel::test]
async fn updating_profile_validates_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({ "name": "" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({ "email": "not-an-email" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({ "name": "x".repeat(300) }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn changing_email_requires_current_password_and_records_pending_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({ "email": "new@example.com" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["current_password"]);

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({
            "email": "new@example.com",
            "current_password": "wrong-password",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["current_password"]);

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({
            "email": "new@example.com",
            "current_password": "password",
        }))
        .await
        .assert_ok()
        .assert_json_path("data.pending_email", "new@example.com");

    let stored = User::query()
        .filter(User::id.eq(user.id))
        .first()
        .await?
        .expect("user exists");
    assert_eq!(stored.email, user.email, "the email changes only after confirmation");
    assert_eq!(stored.pending_email.as_deref(), Some("new@example.com"));
    assert!(stored.pending_email_requested_at.is_some());

    // Submitting the current email again is a no-op and needs no current password.
    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({ "email": user.email }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn pending_email_change_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.delete("/api/account/email/pending")
        .token(&bearer)
        .await
        .assert_conflict()
        .assert_json_path("code", "account.no_pending_email_change");

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({
            "email": "pending@example.com",
            "current_password": "password",
        }))
        .await
        .assert_ok();

    app.delete("/api/account/email/pending")
        .token(&bearer)
        .await
        .assert_no_content();

    let stored = User::query()
        .filter(User::id.eq(user.id))
        .first()
        .await?
        .expect("user exists");
    assert!(stored.pending_email.is_none());
    assert!(stored.pending_email_requested_at.is_none());

    app.delete("/api/account/email/pending")
        .token(&bearer)
        .await
        .assert_conflict()
        .assert_json_path("code", "account.no_pending_email_change");

    Ok(())
}

#[laravel::test]
async fn confirming_password_deletes_the_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.delete("/api/account")
        .token(&bearer)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.delete("/api/account")
        .token(&bearer)
        .json(json!({ "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.delete("/api/account")
        .token(&bearer)
        .json(json!({ "password": "password" }))
        .await
        .assert_no_content();

    let stored = User::query()
        .filter(User::id.eq(user.id))
        .first()
        .await?
        .expect("soft-deleted user row");
    assert!(stored.deleted_at.is_some());

    app.get("/api/account/profile")
        .token(&bearer)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn updating_password_validates_and_replaces_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.put("/api/account/password")
        .token(&bearer)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["current_password", "password"]);

    app.put("/api/account/password")
        .token(&bearer)
        .json(json!({
            "current_password": "wrong",
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["current_password"]);

    app.put("/api/account/password")
        .token(&bearer)
        .json(json!({
            "current_password": "password",
            "password": "new-password-123",
            "password_confirmation": "different-password-123",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.put("/api/account/password")
        .token(&bearer)
        .json(json!({
            "current_password": "password",
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await
        .assert_no_content();

    app.get("/api/account/profile").token(&bearer).await.assert_ok();

    app.post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_unauthorized()
        .assert_json_path("code", "auth.invalid_credentials");

    let (access, _refresh) = login(&app, &user.email, "new-password-123").await;
    app.get("/api/account/profile").token(&access).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn sessions_can_be_listed_and_revoked_only_by_their_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (access, refresh) = login(&app, &user.email, "password").await;
    let refresh_id = token_id(&refresh);

    let list = app.get("/api/account/sessions").token(&access).await;
    list.assert_ok()
        .assert_json_path("meta.pagination.total", 1)
        .assert_json_path("data.0.id", refresh_id)
        .assert_json_path("data.0.is_current", true);

    app.get("/api/account/sessions?per_page=0")
        .token(&access)
        .await
        .assert_unprocessable()
        .assert_invalid(&["per_page"]);

    app.get("/api/account/sessions?sort=unknown")
        .token(&access)
        .await
        .assert_unprocessable()
        .assert_invalid(&["sort"]);

    let other = User::factory().create().await?;
    let other_refresh_id = token_id(&user_refresh_token(&other).await);
    app.delete(format!("/api/account/sessions/{other_refresh_id}"))
        .token(&access)
        .await
        .assert_not_found()
        .assert_json_path("code", "resource.not_found");

    app.delete("/api/account/sessions/999999")
        .token(&access)
        .await
        .assert_not_found();

    app.delete(format!("/api/account/sessions/{refresh_id}"))
        .token(&access)
        .await
        .assert_no_content();

    // Revoking the session also invalidates the access token.
    app.delete(format!("/api/account/sessions/{refresh_id}"))
        .token(&access)
        .await
        .assert_unauthorized();

    Ok(())
}
