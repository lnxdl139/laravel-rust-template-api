use laravel::db::{self, col};

use crate::enums::{ManagerRole, UserStatus};
use crate::models::{Manager, Role};

pub(super) async fn run(exclude_id: u64) -> laravel::Result<Vec<u64>> {
    let Some(role) = Role::query()
        .filter(Role::name.eq(ManagerRole::SuperManager.as_str()) & Role::guard_name.eq(Manager::GUARD_NAME))
        .first()
        .await?
    else {
        return Ok(Vec::new());
    };

    let super_ids: Vec<u64> = db::table("model_has_roles")
        .filter(col("model_type").eq(Manager::MORPH_TYPE) & col("role_id").eq(role.id) & col("model_id").ne(exclude_id))
        .pluck("model_id")
        .await?;

    if super_ids.is_empty() {
        return Ok(Vec::new());
    }

    Manager::query()
        .filter(Manager::id.is_in(&super_ids) & Manager::status.eq(UserStatus::Active) & Manager::deleted_at.is_null())
        .lock_for_update()
        .pluck(Manager::id)
        .await
}
