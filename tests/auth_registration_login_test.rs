use app::enums::TokenAbility;
use app::models::{PersonalAccessToken, User};
use laravel::testing::prelude::*;

async fn create_token(user: &User, ability: TokenAbility) -> String {
    let uid = user.id;
    let plain = laravel::str::random(40);
    let hashed = PersonalAccessToken::hash_token(&plain);
    let expires = (laravel::now() + 60.minutes()).timestamp();

    let id = laravel::db::table("personal_access_tokens")
        .insert_get_id(
            laravel::db::values! {
                "tokenable_type": app::models::User::MORPH_TYPE,
                "tokenable_id": uid,
                "name": "test",
                "token": hashed,
                "abilities": ability.json_array(),
                "expires_at": expires,
                "created_at": expires,
                "updated_at": expires,
            },
            "id",
        )
        .await
        .unwrap();

    format!("{}|{}", id, plain)
}

#[laravel::test]
async fn user_can_register(app: Application) {
    let req = app.post("/api/auth/register");
    let payload = json!({
        "name": "Ada Lovelace",
        "email": "ada@example.com",
        "password": "password123",
        "password_confirmation": "password123",
    });
    let _res = req.json(&payload).await.assert_status(201);

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first()
        .await
        .expect("db error")
        .expect("user should be created");

    assert_eq!(user.name, "Ada Lovelace");
}

#[laravel::test]
async fn registration_requires_unique_email(app: Application) {
    let user = User::factory().create().await.expect("create user");

    let req = app.post("/api/auth/register");
    let payload = json!({
        "name": "Another",
        "email": user.email,
        "password": "password123",
        "password_confirmation": "password123",
    });
    let _res = req.json(&payload).await.assert_status(422);
}

#[laravel::test]
async fn user_can_login(app: Application) {
    let user = User::factory()
        .password("password123")
        .create()
        .await
        .expect("create user");

    let request = app.post("/api/auth/login");
    let payload = json!({
        "email": user.email,
        "password": "password123",
    });
    let res = request.json(&payload).await;
    res.assert_ok();

    let body = res.json();
    assert!(body["data"]["access_token"].is_string());
}

#[laravel::test]
async fn user_can_refresh_token(app: Application) {
    let user = User::factory().create().await.expect("create user");
    let bearer = create_token(&user, TokenAbility::RefreshToken).await;

    let req = app.post("/api/auth/refresh");
    let _res = req.header("Authorization", format!("Bearer {}", bearer)).await;
}

#[laravel::test]
async fn user_can_logout(app: Application) {
    let user = User::factory().create().await.expect("create user");
    let bearer = create_token(&user, TokenAbility::AccessApi).await;
    let auth_hdr = format!("Bearer {}", bearer);

    let req = app.post("/api/auth/logout");
    let _res = req.header("Authorization", auth_hdr).await;
}

use serde_json::json;
