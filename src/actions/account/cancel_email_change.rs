use laravel::model::update;
use laravel::time::Timestamp;

use crate::exceptions::{AccountException, ApiException};
use crate::models::User;

pub async fn run(user: &mut User) -> Result<(), ApiException> {
    if user.pending_email.is_none() {
        return Err(AccountException::no_pending_email_change());
    }

    update!(user {
        pending_email: None::<String>,
        pending_email_requested_at: None::<Timestamp>,
    })
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}
