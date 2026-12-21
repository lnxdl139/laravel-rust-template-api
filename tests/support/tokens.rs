#![allow(dead_code)]

use app::enums::TokenAbility;
use app::models::{Manager, PersonalAccessToken, User};
use laravel::time::ToSpan;

pub async fn user_access_token(user: &User) -> String {
    user_token_with_ttl(user, TokenAbility::AccessApi, 60).await
}

pub async fn user_refresh_token(user: &User) -> String {
    user_token_with_ttl(user, TokenAbility::RefreshToken, 60).await
}

pub async fn expired_user_access_token(user: &User) -> String {
    user_token_with_ttl(user, TokenAbility::AccessApi, -1).await
}

pub async fn expired_user_refresh_token(user: &User) -> String {
    user_token_with_ttl(user, TokenAbility::RefreshToken, -1).await
}

pub async fn user_token_with_ttl(user: &User, ability: TokenAbility, ttl_minutes: i64) -> String {
    insert_token(User::MORPH_TYPE, user.id, ability, ttl_minutes).await
}

pub async fn manager_access_token(manager: &Manager) -> String {
    manager_token_with_ttl(manager, TokenAbility::AccessApi, 60).await
}

pub async fn manager_refresh_token(manager: &Manager) -> String {
    manager_token_with_ttl(manager, TokenAbility::RefreshToken, 60).await
}

pub async fn expired_manager_access_token(manager: &Manager) -> String {
    manager_token_with_ttl(manager, TokenAbility::AccessApi, -1).await
}

pub async fn expired_manager_refresh_token(manager: &Manager) -> String {
    manager_token_with_ttl(manager, TokenAbility::RefreshToken, -1).await
}

pub async fn manager_token_with_ttl(manager: &Manager, ability: TokenAbility, ttl_minutes: i64) -> String {
    insert_token(Manager::MORPH_TYPE, manager.id, ability, ttl_minutes).await
}

async fn insert_token(tokenable_type: &str, tokenable_id: u64, ability: TokenAbility, ttl_minutes: i64) -> String {
    let plain = laravel::str::random(40);
    let hashed = PersonalAccessToken::hash_token(&plain);
    let expires = (laravel::now() + ttl_minutes.minutes()).timestamp();

    let id = laravel::db::table("personal_access_tokens")
        .insert_get_id(
            laravel::db::values! {
                "tokenable_type": tokenable_type,
                "tokenable_id": tokenable_id,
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
        .expect("insert personal access token");

    format!("{id}|{plain}")
}

pub async fn seed_password_reset_token(
    table: &str,
    email: &str,
    plain_token: &str,
    created_at: laravel::time::Timestamp,
) {
    let hashed = laravel::hash::make(plain_token).await.expect("hash reset token");
    let hashed_str = hashed.as_str().to_owned();

    laravel::db::table(table)
        .insert(laravel::db::values! {
            email: email,
            token: &hashed_str,
            created_at: created_at,
        })
        .await
        .expect("insert password reset token");
}
