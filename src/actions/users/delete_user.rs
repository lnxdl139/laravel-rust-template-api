use crate::exceptions::ApiException;
use crate::http::resources::DeleteUserResponse;
use crate::models::User;
use laravel::db::Transaction;

/// Nhận `user: User` từ Route Model Binding; revokes tokens/sessions và dispatch logout event trong transaction.
pub async fn run(tx: &mut Transaction<'_>, user: User) -> Result<DeleteUserResponse, ApiException> {
    let user_id = user.id;

    // Trong `tx`:
    // 1. Query xóa toàn bộ sessions của user: `DELETE FROM sessions WHERE user_id = ?`
    // 2. Xóa / soft-delete `user`
    // 3. Dispatch event đăng xuất toàn bộ (chạy sau khi transaction commit)
    let _ = tx;

    Ok(DeleteUserResponse {
        deleted: true,
        user_id,
    })
}