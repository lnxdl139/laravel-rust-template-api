use laravel::model::update;

use crate::actions::auth::logout_everywhere;
use crate::models::{Account, User};

pub async fn run(user: &mut User) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let account = Account::User(user.clone());
    account.revoke_all_tokens().await?;
    account.delete_passkeys().await?;
    update!(user { deleted_at: Some(now) }).await?;
    logout_everywhere::run(&account).await?;
    Ok(())
}
