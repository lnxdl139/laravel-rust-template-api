use app::enums::ManagerRole;
use app::models::Manager;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::tokens::manager_access_token;

#[laravel::test]
async fn super_manager_can_manage_managers(app: Application) -> laravel::Result<()> {
    let super_mgr = Manager::factory().create().await?;
    super_mgr.assign_role(ManagerRole::SuperManager).await?;

    let bearer = manager_access_token(&super_mgr).await;
    app.get("/api/manager/managers").token(&bearer).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn unauthenticated_manager_cannot_update_profile(app: Application) {
    app.patch("/api/manager/account/profile")
        .json(json!({ "name": "Updated Name" }))
        .await
        .assert_status(401);
}
