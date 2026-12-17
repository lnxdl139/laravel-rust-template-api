use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::db::{self, col};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::enums::{AuthGuard, ManagerRole, MfaMethod, UserStatus};
use crate::models::{Role, TrustedDevice};

#[model(table = "managers")]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct Manager {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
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

impl Manager {
    pub const MORPH_TYPE: &'static str = AuthGuard::Manager.morph_type();
    pub const GUARD_NAME: &'static str = "manager";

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

    pub fn recovery_codes(&self) -> Vec<String> {
        self.two_factor_recovery_codes
            .as_ref()
            .map(|codes| codes.to_vec())
            .unwrap_or_default()
    }

    pub fn remaining_recovery_codes_count(&self) -> usize {
        if !self.has_confirmed_totp() {
            return 0;
        }
        self.recovery_codes().len()
    }

    pub fn available_mfa_methods(&self) -> Vec<MfaMethod> {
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
        methods
    }

    pub fn has_mfa_enabled(&self) -> bool {
        self.has_confirmed_totp() || self.has_email_otp_enabled()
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

    pub async fn roles(&self) -> laravel::Result<Vec<Role>> {
        let role_ids: Vec<u64> = db::table("model_has_roles")
            .filter(col("model_type").eq(Self::MORPH_TYPE) & col("model_id").eq(self.id))
            .pluck("role_id")
            .await?;

        if role_ids.is_empty() {
            return Ok(Vec::new());
        }

        Role::query()
            .filter(Role::id.is_in(&role_ids) & Role::guard_name.eq(Self::GUARD_NAME))
            .order_by(Role::id.asc())
            .get()
            .await
    }

    pub async fn has_role(&self, role: ManagerRole) -> laravel::Result<bool> {
        self.has_any_role(&[role]).await
    }

    pub async fn has_any_role(&self, roles: &[ManagerRole]) -> laravel::Result<bool> {
        let names: Vec<String> = roles.iter().map(|r| r.as_str().to_owned()).collect();
        if names.is_empty() {
            return Ok(false);
        }

        let role_ids: Vec<u64> = Role::query()
            .filter(Role::name.is_in(&names) & Role::guard_name.eq(Self::GUARD_NAME))
            .pluck(Role::id)
            .await?;

        if role_ids.is_empty() {
            return Ok(false);
        }

        db::table("model_has_roles")
            .filter(
                col("model_type").eq(Self::MORPH_TYPE) & col("model_id").eq(self.id) & col("role_id").is_in(&role_ids),
            )
            .exists()
            .await
    }

    pub async fn assign_role(&self, role: ManagerRole) -> laravel::Result<()> {
        let role_row = Role::first_or_create(
            Role::name.eq(role.as_str()) & Role::guard_name.eq(Self::GUARD_NAME),
            create!(Role { .. }),
        )
        .await?;

        let exists = db::table("model_has_roles")
            .filter(
                col("model_type").eq(Self::MORPH_TYPE) & col("model_id").eq(self.id) & col("role_id").eq(role_row.id),
            )
            .exists()
            .await?;

        if !exists {
            let model_type = Self::MORPH_TYPE;
            let model_id = self.id;
            let role_id = role_row.id;
            db::query!(
                "INSERT INTO model_has_roles (role_id, model_type, model_id) VALUES ({role_id}, {model_type}, {model_id})"
            )
            .insert()
            .await?;
        }

        Ok(())
    }

    pub async fn sync_roles(&self, roles: &[ManagerRole]) -> laravel::Result<()> {
        let model_type = Self::MORPH_TYPE;
        let model_id = self.id;

        db::query!("DELETE FROM model_has_roles WHERE model_type = {model_type} AND model_id = {model_id}")
            .delete()
            .await?;

        for role in roles {
            self.assign_role(*role).await?;
        }

        Ok(())
    }
}

impl From<&Manager> for Address {
    fn from(manager: &Manager) -> Self {
        Address::new(&manager.email).with_name(&manager.name)
    }
}

pub struct ManagerPolicy;

const ACCESS_ATTRIBUTES: [&str; 2] = ["status", "roles"];

#[policy]
impl ManagerPolicy {
    pub async fn view_any(actor: &Manager) -> laravel::Result<bool> {
        actor.has_role(ManagerRole::SuperManager).await
    }

    pub async fn view(actor: &Manager, _manager: &Manager) -> laravel::Result<bool> {
        actor.has_role(ManagerRole::SuperManager).await
    }

    pub async fn create(actor: &Manager) -> laravel::Result<bool> {
        actor.has_role(ManagerRole::SuperManager).await
    }

    pub async fn update(actor: &Manager, manager: &Manager, attributes: Vec<String>) -> laravel::Result<bool> {
        if !actor.has_role(ManagerRole::SuperManager).await? {
            return Ok(false);
        }

        if actor.id == manager.id && attributes.iter().any(|attr| ACCESS_ATTRIBUTES.contains(&attr.as_str())) {
            return Ok(false);
        }

        Ok(true)
    }

    pub async fn delete(actor: &Manager, manager: &Manager) -> laravel::Result<bool> {
        Ok(actor.has_role(ManagerRole::SuperManager).await? && actor.id != manager.id)
    }
}

#[factory(Manager)]
pub struct ManagerFactory;

impl ManagerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Manager> {
        create!(Manager {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: Some(laravel::now().timestamp()),
            password: "password",
            status: UserStatus::Active,
        })
    }

    pub fn suspended(self) -> Self {
        self.state(|manager, _| manager.status(UserStatus::Suspended))
    }
}
