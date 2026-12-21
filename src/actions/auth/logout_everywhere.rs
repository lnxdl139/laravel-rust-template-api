use crate::events::UserLoggedOutEverywhereEvent;
use crate::models::Account;

pub async fn run(account: &Account) -> laravel::Result<()> {
    account.revoke_all_tokens().await?;
    UserLoggedOutEverywhereEvent {
        guard: account.guard(),
        account_id: account.id(),
    }
    .dispatch()
    .await?;
    Ok(())
}
