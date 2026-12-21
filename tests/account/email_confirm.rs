use app::models::User;
use app::support::http::sha1_hex;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::links::{self, CONFIRM_EMAIL_CHANGE_PATH};
use crate::support::tokens::user_access_token;

async fn user_with_pending_email(app: &Application) -> laravel::Result<(User, String, String)> {
    let mut user = User::factory().create().await?;
    let bearer = user_access_token(&user).await;

    app.patch("/api/account/profile")
        .token(&bearer)
        .json(json!({
            "email": "new-address@example.com",
            "current_password": "password",
        }))
        .await
        .assert_ok()
        .assert_json_path("data.pending_email", "new-address@example.com");

    user = User::query()
        .filter(User::id.eq(user.id))
        .first()
        .await?
        .expect("user exists");
    assert_eq!(user.pending_email.as_deref(), Some("new-address@example.com"));

    Ok((user, bearer, "new-address@example.com".to_owned()))
}

async fn confirm(app: &Application, query: &str) -> laravel::testing::TestResponse {
    // The signed-link parameters are sent as JSON because the input binding
    // for `ConfirmEmailChangeInput` reads request input (body), not the query string.
    let json = links::query_json(query);
    app.post(links::signed_uri(CONFIRM_EMAIL_CHANGE_PATH, query))
        .json(json)
        .await
}

#[laravel::test]
async fn confirming_email_change_updates_email_and_revokes_tokens(app: Application) -> laravel::Result<()> {
    let (user, bearer, pending) = user_with_pending_email(&app).await?;
    let query = links::signed_query(CONFIRM_EMAIL_CHANGE_PATH, user.id, &sha1_hex(&pending), 60);

    confirm(&app, &query).await.assert_no_content();

    let updated = User::query()
        .filter(User::id.eq(user.id))
        .first()
        .await?
        .expect("user still exists");
    assert_eq!(updated.email, pending);
    assert!(updated.pending_email.is_none());
    assert!(updated.pending_email_requested_at.is_none());
    assert!(updated.email_verified_at.is_some(), "the new email is verified");

    app.get("/api/account/profile")
        .token(&bearer)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn confirming_email_change_to_a_taken_email_conflicts(app: Application) -> laravel::Result<()> {
    let (user, _bearer, pending) = user_with_pending_email(&app).await?;
    let mut other = User::factory().create().await?;
    update!(other { email: pending.clone() }).await?;

    let query = links::signed_query(CONFIRM_EMAIL_CHANGE_PATH, user.id, &sha1_hex(&pending), 60);
    confirm(&app, &query)
        .await
        .assert_conflict()
        .assert_json_path("code", "account.email_taken");

    Ok(())
}

#[laravel::test]
async fn confirming_email_change_rejects_invalid_and_expired_links(app: Application) -> laravel::Result<()> {
    let (user, _bearer, pending) = user_with_pending_email(&app).await?;
    let hash = sha1_hex(&pending);

    let query = links::signed_query(CONFIRM_EMAIL_CHANGE_PATH, user.id, &hash, 60);
    confirm(&app, &links::tamper_signature(&query))
        .await
        .assert_bad_request()
        .assert_json_path("code", "account.email_change_link_invalid");

    let wrong_hash_query = links::signed_query(
        CONFIRM_EMAIL_CHANGE_PATH,
        user.id,
        &sha1_hex("wrong-email@example.com"),
        60,
    );
    confirm(&app, &wrong_hash_query)
        .await
        .assert_bad_request()
        .assert_json_path("code", "account.email_change_link_invalid");

    let expired = links::expired_signed_query(CONFIRM_EMAIL_CHANGE_PATH, user.id, &hash);
    confirm(&app, &expired)
        .await
        .assert_bad_request()
        .assert_json_path("code", "account.email_change_link_expired");

    Ok(())
}

#[laravel::test]
async fn confirming_email_change_validates_signed_params_and_user_existence(app: Application) -> laravel::Result<()> {
    app.post(CONFIRM_EMAIL_CHANGE_PATH)
        .await
        .assert_unprocessable()
        .assert_invalid(&["id", "hash", "expires", "signature"]);

    let missing = User::factory().create().await?;
    let query = links::signed_query(
        CONFIRM_EMAIL_CHANGE_PATH,
        missing.id + 10_000,
        &sha1_hex("nobody@example.com"),
        60,
    );
    confirm(&app, &query).await.assert_not_found();

    // A validity-signed link still fails when the account has no pending change.
    let user = User::factory().create().await?;
    let query = links::signed_query(CONFIRM_EMAIL_CHANGE_PATH, user.id, &sha1_hex("pending@example.com"), 60);
    confirm(&app, &query)
        .await
        .assert_bad_request()
        .assert_json_path("code", "account.email_change_link_invalid");

    Ok(())
}
