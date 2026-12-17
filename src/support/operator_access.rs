use laravel::http::Request;

use crate::config::auth::AppSettings;

pub struct OperatorAccess;

impl OperatorAccess {
    pub fn allows(request: &Request, app_env: &str, settings: &AppSettings) -> bool {
        if app_env == "local" {
            return true;
        }

        if request.header("basic-auth-verified") != Some("1") && request.header("x-basic-auth-verified") != Some("1") {
            return false;
        }

        if settings.operator_allowed_ips.is_empty() {
            return true;
        }

        let ip = request.ip().to_string();
        settings.operator_allowed_ips.iter().any(|allowed| allowed == &ip)
    }
}
