#![allow(dead_code)]

use std::time::{Duration, SystemTime};

use app::support::http::SignedLink;

pub const VERIFY_EMAIL_PATH: &str = "/api/auth/email/verify";
pub const CONFIRM_EMAIL_CHANGE_PATH: &str = "/api/account/email/confirm";

pub fn signed_query(api_route_path: &str, id: u64, hash: &str, ttl_minutes: u64) -> String {
    query_at(api_route_path, id, hash, ttl_minutes, current_time())
}

pub fn expired_signed_query(api_route_path: &str, id: u64, hash: &str) -> String {
    let now = current_time()
        .checked_sub(Duration::from_secs(3600))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    query_at(api_route_path, id, hash, 0, now)
}

pub fn signed_uri(api_route_path: &str, query: &str) -> String {
    format!("{api_route_path}?{query}")
}

pub fn tamper_signature(query: &str) -> String {
    match query.rsplit_once("signature=") {
        Some((prefix, _)) => format!(
            "{prefix}signature={}",
            "0000000000000000000000000000000000000000000000000000000000000000"
        ),
        None => query.to_owned(),
    }
}

fn current_time() -> SystemTime {
    SystemTime::try_from(laravel::now().timestamp()).unwrap_or(SystemTime::UNIX_EPOCH)
}

fn query_at(api_route_path: &str, id: u64, hash: &str, ttl_minutes: u64, now: SystemTime) -> String {
    let cfg = laravel::config();
    let key = cfg.app.key.as_deref().unwrap_or("");
    let url = SignedLink::build_frontend_url(
        key,
        "http://localhost",
        "signed-link",
        api_route_path,
        id,
        hash,
        ttl_minutes,
        now,
    )
    .expect("build signed link");

    url.split_once('?')
        .map(|(_, query)| query.to_owned())
        .expect("signed link has a query string")
}

/// Parses a signed-link query string into the JSON input the confirm endpoints expect.
pub fn query_json(query: &str) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        object.insert(key.to_string(), serde_json::Value::String(value.into_owned()));
    }
    serde_json::Value::Object(object)
}
