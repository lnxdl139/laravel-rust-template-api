use laravel::prelude::*;

use crate::http::handlers::{verify_email, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/verify-email/{id}/{hash}", verify_email::verify);

    route.fallback(async || laravel::abort(404));
}
