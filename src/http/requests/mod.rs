pub mod account_req;
pub mod auth_req;
pub mod management_req;
pub mod mfa_req;

pub use account_req::{ConfirmEmailChangeInput, ConfirmPasswordInput, UpdateManagerProfileInput, UpdatePasswordInput};
pub use auth_req::{
    ForgotPasswordInput, LoginInput, RegisterInput, ResetPasswordInput, UpdateUserProfileInput, VerifyEmailInput,
};
pub use management_req::{StoreManagerInput, StoreUserInput, UpdateManagerInput, UpdateUserInput};
pub use mfa_req::{
    ConfirmTotpInput, MfaChallengeInput, PasskeyLoginInput, StorePasskeyInput, VerifyMfaChallengeInput,
    VerifyMfaPasskeyInput,
};

use laravel::http::Request;
use laravel::validation::InvalidInput;

use crate::queries::{QuerySpec, QueryValue, ValidatedQuery, validate_request};

pub fn validated_query(
    request: &Request,
    spec: &QuerySpec,
    extra: impl Fn(&str, &QueryValue, &mut InvalidInput),
) -> laravel::Result<ValidatedQuery> {
    validate_request(request, spec, extra).map_err(|invalid| laravel::Error::new(422, invalid))
}
