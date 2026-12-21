use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::enums::{AuthGuard, ManagerRole, MfaMethod, UserStatus};
use crate::models::{Manager, TrustedDevice};

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    pub pending_email: Option<String>,
    pub pending_email_requested_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub status: UserStatus,
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<Encrypted<Vec<String>>>,
    pub two_factor_confirmed_at: Option<Timestamp>,
    pub email_otp_enabled_at: Option<Timestamp>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl User {
    pub const MORPH_TYPE: &'static str = AuthGuard::User.morph_type();

    pub fn is_active(&self) -> bool {
        self.status == UserStatus::Active && self.deleted_at.is_none()
    }

    pub fn has_confirmed_totp(&self) -> bool {
        self.two_factor_secret.is_some() && self.two_factor_confirmed_at.is_some()
    }

    pub fn has_pending_totp(&self) -> bool {
        self.two_factor_secret.is_some() && self.two_factor_confirmed_at.is_none()
    }

    pub fn has_email_otp_enabled(&self) -> bool {
        self.email_otp_enabled_at.is_some()
    }

    pub async fn has_passkeys_enabled(&self) -> laravel::Result<bool> {
        laravel_passkeys::Passkey::query()
            .filter(laravel_passkeys::Passkey::user_id.eq(self.id))
            .exists()
            .await
    }

    pub async fn passkeys_count(&self) -> laravel::Result<u64> {
        laravel_passkeys::Passkey::query()
            .filter(laravel_passkeys::Passkey::user_id.eq(self.id))
            .count()
            .await
    }

    pub async fn active_trusted_devices_count(&self) -> laravel::Result<u64> {
        TrustedDevice::query()
            .filter(
                TrustedDevice::authenticatable_type.eq(Self::MORPH_TYPE)
                    & TrustedDevice::authenticatable_id.eq(self.id)
                    & TrustedDevice::expires_at.gt(laravel::now().timestamp()),
            )
            .count()
            .await
    }

    pub fn recovery_codes(&self) -> Vec<String> {
        self.two_factor_recovery_codes
            .as_ref()
            .map_or_default(|codes| codes.to_vec())
    }

    pub fn remaining_recovery_codes_count(&self) -> usize {
        if !self.has_confirmed_totp() {
            return 0;
        }
        self.recovery_codes().len()
    }

    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    pub async fn available_mfa_methods(&self) -> laravel::Result<Vec<MfaMethod>> {
        let mut methods = Vec::new();
        if self.has_confirmed_totp() {
            methods.push(MfaMethod::Totp);
        }
        if self.has_email_otp_enabled() {
            methods.push(MfaMethod::Email);
        }
        if self.remaining_recovery_codes_count() > 0 {
            methods.push(MfaMethod::RecoveryCode);
        }
        Ok(methods)
    }

    pub async fn has_mfa_enabled(&self) -> laravel::Result<bool> {
        Ok(self.has_confirmed_totp() || self.has_email_otp_enabled() || self.has_passkeys_enabled().await?)
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(actor: &Manager) -> laravel::Result<bool> {
        actor
            .has_any_role(&[ManagerRole::SuperManager, ManagerRole::Manager])
            .await
    }

    pub async fn view(actor: &Manager, _user: &User) -> laravel::Result<bool> {
        actor
            .has_any_role(&[ManagerRole::SuperManager, ManagerRole::Manager])
            .await
    }

    pub async fn create(actor: &Manager) -> laravel::Result<bool> {
        actor
            .has_any_role(&[ManagerRole::SuperManager, ManagerRole::Manager])
            .await
    }

    pub async fn update(actor: &Manager, _user: &User) -> laravel::Result<bool> {
        actor
            .has_any_role(&[ManagerRole::SuperManager, ManagerRole::Manager])
            .await
    }

    pub async fn delete(actor: &Manager, _user: &User) -> laravel::Result<bool> {
        actor
            .has_any_role(&[ManagerRole::SuperManager, ManagerRole::Manager])
            .await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: Some(laravel::now().timestamp()),
            password: "password",
            status: UserStatus::Active,
        })
    }

    #[must_use]
    pub fn password(self, password: impl Into<String>) -> Self {
        let p = password.into();
        self.state(move |user, _| user.password(p.clone()))
    }

    #[must_use]
    pub fn suspended(self) -> Self {
        self.state(|user, _| user.status(UserStatus::Suspended))
    }
}
