use crate::events::UserPasswordChangedEvent;
use crate::models::{Account, PersonalAccessToken};

pub async fn run(
    account: &mut Account,
    new_password: &str,
    current_token: Option<&PersonalAccessToken>,
) -> laravel::Result<()> {
    account.update_password(new_password).await?;

    if let Some(token) = current_token {
        let mut keep = vec![token.id];
        if let Some(refresh_id) = token.refresh_token_id {
            keep.push(refresh_id);
        }
        account.revoke_tokens_except(&keep).await?;
    } else {
        account.revoke_all_tokens().await?;
    }

    UserPasswordChangedEvent {
        guard: account.guard(),
        account_id: account.id(),
    }
    .dispatch()
    .await?;

    Ok(())
}
