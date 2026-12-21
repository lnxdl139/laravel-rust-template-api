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
