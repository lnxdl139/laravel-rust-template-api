use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::lang::Locale;

#[derive(Clone, Copy, Debug)]
pub struct RequestLocale(pub Locale);

pub fn resolve_from_request(request: &Request) -> Locale {
    if let Some(existing) = request.extension::<RequestLocale>() {
        return existing.0;
    }

    let default_locale =
        Locale::parse(&laravel::config().section::<crate::config::auth::AppSettings>().locale).unwrap_or(Locale::En);
    Locale::from_accept_language(request.header("accept-language"), default_locale)
}

#[middleware]
pub async fn set_locale(mut request: Request, next: Next) -> Response {
    let locale = resolve_from_request(&request);
    request.extensions_mut().insert(RequestLocale(locale));

    next.run(request).await.with_header("Content-Language", locale.code())
}
