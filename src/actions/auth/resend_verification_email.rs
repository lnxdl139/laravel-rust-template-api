use laravel::auth::MustVerifyEmail;
use laravel::mail;

use crate::enums::QueuePriority;
use crate::exceptions::{ApiException, AuthException};
use crate::lang::Locale;
use crate::mail::VerifyEmailMail;
use crate::models::User;

pub async fn run(user: &User, locale: Locale) -> Result<(), ApiException> {
    if user.has_verified_email() {
        return Err(AuthException::email_already_verified());
    }

    let (verification_url, expire_minutes) =
        VerifyEmailMail::build_url(user.id, &user.email).map_err(|_| ApiException::localized("server.error", 500))?;

    mail::to(user)
        .queue(VerifyEmailMail {
            locale,
            verification_url,
            expire_minutes,
        })
        .on_queue(QueuePriority::Default.as_str())
        .await
        .map_err(|_| ApiException::localized("server.error", 500))?;

    Ok(())
}
