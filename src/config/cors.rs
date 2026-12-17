use laravel::config::cors::{Allowed, Cors};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

#[config::section]
fn cors(env: &Env) -> Cors {
    let raw_origins: String = env
        .get("CORS_ALLOWED_ORIGINS")
        .or_else(|| env.get("FRONTEND_URL"))
        .unwrap_or_else(|| "http://localhost:3000".to_owned());

    let origins: Vec<String> = raw_origins
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::to_owned)
        .collect();

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: if origins.is_empty() {
            Allowed::Any
        } else {
            Allowed::only(origins)
        },
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: false,
    }
}
