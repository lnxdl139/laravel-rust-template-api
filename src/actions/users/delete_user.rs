use laravel::model::update;

use crate::enums::AuthGuard;
use crate::events::UserLoggedOutEverywhereEvent;
use crate::models::{Account, User};

pub async fn run(user: &mut User) -> laravel::Result<()> {
    let account = Account::User(user.clone());
    account.revoke_all_tokens().await?;
    account.delete_passkeys().await?;

    let now = laravel::now().timestamp();
    update!(user { deleted_at: Some(now) }).await?;

    UserLoggedOutEverywhereEvent {
        guard: AuthGuard::User,
        account_id: user.id,
    }
    .dispatch()
    .await?;

    Ok(())
}
