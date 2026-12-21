use app::enums::TokenAbility;
use app::models::{PersonalAccessToken, User};
use laravel::testing::prelude::*;

async fn create_user_token(user: &User, ability: TokenAbility) -> String {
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
async fn authenticated_user_can_view_profile(app: Application) {
    let user = User::factory().create().await.expect("create user");
    let bearer = create_user_token(&user, TokenAbility::AccessApi).await;
    let email = user.email.clone();

    let req = app.get("/api/account/profile");
    let _res = req
        .header("Authorization", format!("Bearer {}", bearer))
        .await
        .assert_ok()
        .assert_json_path("data.id", user.id)
        .assert_json_path("data.email", &email);
}

#[laravel::test]
async fn unauthenticated_user_cannot_view_profile(app: Application) {
    let req = app.get("/api/account/profile");
    let _res = req.await.assert_status(401);
}

#[laravel::test]
async fn user_can_update_profile(app: Application) {
    let user = User::factory().create().await.expect("create user");
    let bearer = create_user_token(&user, TokenAbility::AccessApi).await;

    let req = app.patch("/api/account/profile");
    let _res = req
        .header("Authorization", format!("Bearer {}", bearer))
        .json(json!({
            "name": "Updated Name",
        }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Updated Name");
}

use serde_json::json;
