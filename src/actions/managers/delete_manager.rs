use laravel::model::update;

use crate::enums::{AuthGuard, ManagerRole, UserStatus};
use crate::events::UserLoggedOutEverywhereEvent;
use crate::exceptions::{ApiException, ManagerException, OrServerError};
use crate::models::{Account, Manager};

use super::other_active_super_manager_ids;

pub async fn run(manager: &mut Manager) -> Result<(), ApiException> {
    let is_super = manager.has_role(ManagerRole::SuperManager).await.or_500()?;

    if is_super && manager.status == UserStatus::Active {
        let others = other_active_super_manager_ids::run(manager.id).await.or_500()?;
        if others.is_empty() {
            return Err(ManagerException::last_active_super_manager());
        }
    }

    Account::Manager(manager.clone()).revoke_all_tokens().await.or_500()?;

    let now = laravel::now().timestamp();
    update!(manager { deleted_at: Some(now) }).await.or_500()?;

    UserLoggedOutEverywhereEvent {
        guard: AuthGuard::Manager,
        account_id: manager.id,
    }
    .dispatch()
    .await
    .or_500()?;

    Ok(())
}
