use laravel::config::Section;
use laravel::time::ExactDuration;

#[derive(Debug, Clone, Section)]
pub struct AppSettings {
    #[env("FRONTEND_URL", default = "http://localhost:3000")]
    pub frontend_url: String,

    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted_proxies: Vec<String>,

    #[env("OPERATOR_ALLOWED_IPS", separator = ",")]
    pub operator_allowed_ips: Vec<String>,

    #[env("APP_SHORT_NAME")]
    pub short_name: Option<String>,

    #[env("APP_LOCALE", default = "en")]
    pub locale: String,
}

impl AppSettings {
    pub fn frontend_base_url(&self) -> &str {
        self.frontend_url.trim_end_matches('/')
    }
}

#[derive(Debug, Clone, Section)]
pub struct AuthSettings {
    #[env("SANCTUM_ACCESS_TOKEN_TTL", minutes, default = 60)]
    pub access_token_ttl: ExactDuration,

    #[env("SANCTUM_REFRESH_TOKEN_TTL", minutes, default = 43200)]
    pub refresh_token_ttl: ExactDuration,

    #[env("SANCTUM_TOKEN_PREFIX", default = "")]
    pub token_prefix: String,

    #[env("AUTH_VERIFICATION_EXPIRE", minutes, default = 60)]
    pub verification_expire: ExactDuration,

    #[env("AUTH_PASSWORD_RESET_EXPIRE", minutes, default = 60)]
    pub password_reset_expire: ExactDuration,

    #[env("AUTH_PASSWORD_RESET_THROTTLE", seconds, default = 60)]
    pub password_reset_throttle: ExactDuration,

    #[env("MANAGER_SEED_NAME", default = "Super Manager")]
    pub seed_manager_name: String,

    #[env("MANAGER_SEED_EMAIL", default = "manager@example.com")]
    pub seed_manager_email: String,

    #[env("MANAGER_SEED_PASSWORD", default = "password123")]
    pub seed_manager_password: Option<String>,
}

impl AuthSettings {
    pub fn access_token_ttl_minutes(&self) -> u64 {
        (self.access_token_ttl.as_secs() / 60).max(1)
    }

    pub fn refresh_token_ttl_minutes(&self) -> u64 {
        (self.refresh_token_ttl.as_secs() / 60).max(1)
    }

    pub fn verification_expire_minutes(&self) -> u64 {
        (self.verification_expire.as_secs() / 60).max(1)
    }

    pub fn password_reset_expire_minutes(&self, _guard: crate::enums::AuthGuard) -> u64 {
        (self.password_reset_expire.as_secs() / 60).max(1)
    }
}
