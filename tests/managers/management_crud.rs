use app::enums::ManagerRole;
use app::models::Manager;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::tokens::manager_access_token;

async fn manager_with_role(role: ManagerRole) -> laravel::Result<Manager> {
    let manager = Manager::factory().create().await?;
    manager.assign_role(role).await?;
    Ok(manager)
}

#[laravel::test]
async fn manager_without_role_cannot_list_users(app: Application) -> laravel::Result<()> {
    let manager = Manager::factory().create().await?;
    let bearer = manager_access_token(&manager).await;
    let response = app.get("/api/manager/users").token(&bearer).await;
    response.assert_forbidden().assert_json_path("code", "auth.forbidden");
    Ok(())
}

#[laravel::test]
async fn manager_without_role_cannot_access_managers_collection(app: Application) -> laravel::Result<()> {
    let manager = Manager::factory().create().await?;
    let bearer = manager_access_token(&manager).await;
    let response = app.get("/api/manager/managers").token(&bearer).await;
    response.assert_forbidden().assert_json_path("code", "auth.forbidden");
    Ok(())
}

#[laravel::test]
async fn manager_role_can_create_list_and_show_a_user(app: Application) -> laravel::Result<()> {
    let manager = manager_with_role(ManagerRole::Manager).await?;
    let bearer = manager_access_token(&manager).await;

    let response = app
        .post("/api/manager/users")
        .token(&bearer)
        .json(json!({
            "name": "Grace Hopper",
            "email": "grace@example.com",
            "password": "password123",
        }))
        .await;
    response.assert_created();
    let user_id = response.json()["data"]["id"].as_u64().expect("user id");

    let list = app.get("/api/manager/users").token(&bearer).await;
    list.assert_ok();
    list.assert_json_path("meta.pagination.total", 1);

    let show = app.get(format!("/api/manager/users/{user_id}")).token(&bearer).await;
    show.assert_ok();
    show.assert_json_path("data.id", user_id);

    Ok(())
}

#[laravel::test]
async fn manager_user_update_and_delete(app: Application) -> laravel::Result<()> {
    let manager = manager_with_role(ManagerRole::Manager).await?;
    let bearer = manager_access_token(&manager).await;

    let response = app
        .post("/api/manager/users")
        .token(&bearer)
        .json(json!({
            "name": "Alan Turing",
            "email": "alan@example.com",
            "password": "password123",
        }))
        .await;
    response.assert_created();
    let user_id = response.json()["data"]["id"].as_u64().expect("user id");

    let updated = app
        .patch(format!("/api/manager/users/{user_id}"))
        .token(&bearer)
        .json(json!({ "name": "Updated Name" }))
        .await;
    updated.assert_ok();
    updated.assert_json_path("data.name", "Updated Name");

    let _deleted = app
        .delete(format!("/api/manager/users/{user_id}"))
        .token(&bearer)
        .await
        .assert_no_content();

    Ok(())
}

#[laravel::test]
async fn manager_user_missing_returns_404(app: Application) -> laravel::Result<()> {
    let manager = manager_with_role(ManagerRole::Manager).await?;
    let bearer = manager_access_token(&manager).await;
    let response = app.get("/api/manager/users/999999").token(&bearer).await;
    response.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn manager_user_validation_returns_422(app: Application) -> laravel::Result<()> {
    let manager = manager_with_role(ManagerRole::Manager).await?;
    let bearer = manager_access_token(&manager).await;
    let response = app
        .post("/api/manager/users")
        .token(&bearer)
        .json(json!({ "email": "missing-name@example.com", "password": "password123" }))
        .await;
    response.assert_unprocessable().assert_invalid(&["name"]);
    Ok(())
}

#[laravel::test]
async fn super_manager_can_create_a_manager(app: Application) -> laravel::Result<()> {
    let super_mgr = manager_with_role(ManagerRole::SuperManager).await?;
    let bearer = manager_access_token(&super_mgr).await;

    let response = app
        .post("/api/manager/managers")
        .token(&bearer)
        .json(json!({
            "name": "Manager Two",
            "email": "manager2@example.com",
            "password": "password123",
        }))
        .await;
    response.assert_created();
    let manager_id = response.json()["data"]["id"].as_u64().expect("manager id");

    let show = app
        .get(format!("/api/manager/managers/{manager_id}"))
        .token(&bearer)
        .await;
    show.assert_ok();
    show.assert_json_path("data.id", manager_id);

    Ok(())
}

#[laravel::test]
async fn manager_cannot_create_a_manager(app: Application) -> laravel::Result<()> {
    let manager = Manager::factory().create().await?;
    let bearer = manager_access_token(&manager).await;
    let response = app
        .post("/api/manager/managers")
        .token(&bearer)
        .json(json!({
            "name": "Manager Two",
            "email": "manager2@example.com",
            "password": "password123",
        }))
        .await;
    response.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn super_manager_cannot_update_self_status(app: Application) -> laravel::Result<()> {
    let super_mgr = manager_with_role(ManagerRole::SuperManager).await?;
    let bearer = manager_access_token(&super_mgr).await;
    let response = app
        .patch(format!("/api/manager/managers/{}", super_mgr.id))
        .token(&bearer)
        .json(json!({ "status": "suspended" }))
        .await;
    response.assert_forbidden().assert_json_path("code", "auth.forbidden");
    Ok(())
}
