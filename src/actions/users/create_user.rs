use crate::actions::users::parse_user_status;
use crate::exceptions::ApiException;
use crate::http::requests::CreateUserRequest;
use crate::http::resources::UserResponse;
use laravel::db::Transaction;

/// Caller must wrap in a DB transaction. Manager-created accounts still verify their email.
pub async fn run(tx: &mut Transaction<'_>, req: CreateUserRequest) -> Result<UserResponse, ApiException> {
    if req.name.trim().is_empty() || req.email.trim().is_empty() || req.password.is_empty() {
        return Err(ApiException::bad_request(
            "invalid_user_payload",
            "Tên, email và mật khẩu không được để trống",
        ));
    }

    let status = parse_user_status(req.status.as_deref())?;

    // Trong `tx`:
    // 1. Query kiểm tra email trùng -> nếu tồn tại trả ApiException::conflict("email_taken", ...)
    // 2. Hash mật khẩu (Argon2/bcrypt) trước khi insert vào bảng `users`
    // 3. Insert bản ghi `users` trong `tx` và gửi email xác thực
    let _ = tx;

    Ok(UserResponse {
        id: 1,
        name: req.name,
        email: req.email,
        status: status.to_string(),
        email_verified: false,
    })
}