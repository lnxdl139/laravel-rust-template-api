use laravel::model::update;
use laravel::time::Timestamp;
use subtle::ConstantTimeEq;

use crate::actions::auth::logout_everywhere;
use crate::events::UserEmailChangedEvent;
use crate::exceptions::{AccountException, ApiException};
use crate::models::{Account, User};
use crate::support::http::sha1_hex;

pub async fn run(user: &mut User, hash_param: &str) -> Result<(), ApiException> {
    let Some(pending_email) = user.pending_email.clone() else {
        return Err(AccountException::email_change_link_invalid());
    };

    let expected = sha1_hex(&pending_email);
    if !bool::from(expected.as_bytes().ct_eq(hash_param.as_bytes())) {
        return Err(AccountException::email_change_link_invalid());
    }

    let taken = User::query()
        .filter(User::email.eq(&pending_email) & User::id.ne(user.id) & User::deleted_at.is_null())
        .exists()
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    if taken {
        return Err(AccountException::email_taken());
    }

    let previous_email = user.email.clone();
    let now = laravel::now().timestamp();

    update!(user {
        email: pending_email.clone(),
        email_verified_at: Some(now),
        pending_email: None::<String>,
        pending_email_requested_at: None::<Timestamp>,
    })
    .await
    .map_err(|_| AccountException::email_taken())?;

    let account = Account::User(user.clone());
    logout_everywhere::run(&account)
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    UserEmailChangedEvent {
        user_id: user.id,
        previous_email,
        current_email: pending_email,
    }
    .dispatch()
    .await
    .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}
