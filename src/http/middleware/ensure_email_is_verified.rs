use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::exceptions::AuthException;
use crate::models::User;

#[middleware]
pub async fn ensure_email_is_verified(request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = request.user::<User>().await?
        && user.email_verified_at.is_none()
    {
        return Err(AuthException::email_not_verified().into());
    }

    Ok(next.run(request).await)
}
