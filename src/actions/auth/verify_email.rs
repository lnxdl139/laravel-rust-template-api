use laravel::auth::MustVerifyEmail;
use laravel::model::update;
use subtle::ConstantTimeEq;

use crate::events::UserVerified;
use crate::exceptions::{ApiException, AuthException, OrServerError};
use crate::models::User;
use crate::support::http::sha1_hex;

pub async fn run(user: &mut User, hash_param: &str) -> Result<(), ApiException> {
    let expected = sha1_hex(&user.email);
    if !bool::from(expected.as_bytes().ct_eq(hash_param.as_bytes())) {
        return Err(AuthException::invalid_verification_link());
    }

    if user.has_verified_email() {
        return Ok(());
    }

    let now = laravel::now().timestamp();
    update!(user {
        email_verified_at: Some(now)
    })
    .await
    .or_500()?;

    UserVerified { user_id: user.id }.dispatch().await.or_500()?;

    Ok(())
}
