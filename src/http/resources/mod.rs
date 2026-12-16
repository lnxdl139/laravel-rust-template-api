pub mod api_resource;
pub mod user_res;

pub use api_resource::{ApiResource, PaginationMeta};
pub use user_res::{DeleteUserResponse, UserResponse};

use serde::Serialize;

pub trait IntoApiResource: Serialize + Sized {
    fn into_resource(self) -> ApiResource<Self> {
        ApiResource::make(self)
    }
}