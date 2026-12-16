use crate::actions::users::parse_user_status;
use crate::exceptions::ApiException;
use crate::http::requests::UpdateUserRequest;
use crate::http::resources::UserResponse;
use crate::models::User;
use laravel::db::Transaction;

/// Nhận `user: User` từ Route Model Binding và thực thi cập nhật trong transaction.
pub async fn run(
    tx: &mut Transaction<'_>,
    mut user: User,
    req: UpdateUserRequest,
) -> Result<UserResponse, ApiException> {
    if let Some(raw_status) = req.status.as_deref() {
        user.status = parse_user_status(Some(raw_status))?.to_string();
    }

    if let Some(name) = req.name {
        if name.trim().is_empty() {
            return Err(ApiException::bad_request(
                "invalid_user_name",
                "Tên người dùng không được để trống",
            ));
        }
        user.name = name;
    }

    if let Some(email) = req.email {
        if email.trim().is_empty() {
            return Err(ApiException::bad_request(
                "invalid_user_email",
                "Email không được để trống",
            ));
        }
        // Query kiểm tra email mới không trùng user khác trong `tx`
        user.email = email;
    }

    if let Some(new_password) = req.password {
        if new_password.is_empty() {
            return Err(ApiException::bad_request(
                "invalid_user_password",
                "Mật khẩu mới không được để trống",
            ));
        }
        // Hash `new_password` trước khi lưu
    }

    // Lưu cập nhật `user` xuống DB trong `tx`
    let _ = tx;

    Ok(UserResponse::from(user))
}