use app::enums::{ManagerRole, TokenAbility};
use app::models::{Manager, PersonalAccessToken};
use laravel::testing::prelude::*;

async fn create_manager_token(manager: &Manager, ability: TokenAbility) -> String {
    let uid = manager.id;
    let plain = laravel::str::random(40);
    let hashed = PersonalAccessToken::hash_token(&plain);
    let expires = (laravel::now() + 60.minutes()).timestamp();

    let id = laravel::db::table("personal_access_tokens")
        .insert_get_id(
            laravel::db::values! {
                "tokenable_type": Manager::MORPH_TYPE,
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
async fn super_manager_can_manage_managers(app: Application) {
    let super_mgr = Manager::factory().create().await.expect("create super manager");

    super_mgr
        .assign_role(ManagerRole::SuperManager)
        .await
        .expect("assign super manager role");

    let bearer = create_manager_token(&super_mgr, TokenAbility::AccessApi).await;

    let req = app.get("/api/manager/managers");
    let _res = req
        .header("Authorization", format!("Bearer {}", bearer))
        .await
        .assert_ok();
}
