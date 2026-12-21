use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::auth::AppSettings;
use crate::exceptions::{register_error_handlers, register_reporter};
use crate::http::middleware::{
    HandleInertiaRequests, assign_request_id::assign_request_id, example_middleware,
    force_json_response::force_json_response, set_locale::set_locale, throttle_api,
};
use crate::models::User;
use crate::routes;
use crate::rules::normalize_email_input;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(laravel_passkeys::Passkeys::<User>::new().redirect("/dashboard"));
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .api(routes::manager::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let app_settings = config.section::<AppSettings>();
            if !app_settings.trusted_proxies.is_empty() {
                let _ = middleware.try_trust_proxies(&app_settings.trusted_proxies);
            }

            middleware
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests))
                        .append(example_middleware);
                })
                .api(|api| {
                    api.prepend(normalize_email_input)
                        .prepend(set_locale)
                        .prepend(force_json_response)
                        .prepend(assign_request_id)
                        .append(throttle_api);
                });
        })
        .with_errors(|errors, _| {
            register_error_handlers(errors);
            register_reporter(errors);
        })
}

pub fn create() -> Application {
    configure().create()
}
