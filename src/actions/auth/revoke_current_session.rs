use crate::models::{Account, PersonalAccessToken};

pub async fn run(account: &Account, current_token: &PersonalAccessToken) -> laravel::Result<()> {
    let target_id = current_token.refresh_token_id.unwrap_or(current_token.id);
    PersonalAccessToken::query()
        .filter(
            PersonalAccessToken::id.eq(target_id)
                & PersonalAccessToken::tokenable_type.eq(account.morph_type())
                & PersonalAccessToken::tokenable_id.eq(account.id()),
        )
        .delete()
        .await?;
    Ok(())
}
