use laravel::http::{IntoResponse, Response};
use laravel::prelude::*;

use crate::actions::auth as auth_actions;
use crate::exceptions::AuthException;
use crate::models::User;

/// Web page behind the email-verification link that [`crate::mail::VerifyEmailMail`] sends.
///
/// The framework requires a route marked `#[laravel::auth::page(verify_email)]` whose URI
/// contains `{id}` and `{hash}` because `User` derives `MustVerifyEmail`.
#[laravel::auth::page(verify_email)]
pub async fn verify(Params((id, hash)): Params<(i64, String)>) -> laravel::Result<Response> {
    let user = User::query()
        .filter(User::id.eq(u64::try_from(id).unwrap_or_default()) & User::deleted_at.is_null())
        .first_or_fail()
        .await
        .map_err(|_err| laravel::Error::new(404, AuthException::invalid_verification_link()))?;

    let mut user = user.clone();
    auth_actions::verify_email::run(&mut user, &hash)
        .await
        .map_err(|_err| laravel::Error::new(400, AuthException::invalid_verification_link()))?;

    Ok(redirect!(crate::http::handlers::welcome::show).into_response())
}
