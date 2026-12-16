use crate::actions::users::parse_user_status;
use crate::exceptions::ApiException;
use crate::http::requests::ListUsersQuery;
use crate::http::resources::{PaginationMeta, UserResponse};
use crate::models::User;

/// Dùng query trực tiếp cho danh sách có lọc và phân trang
pub async fn run_all(filter: ListUsersQuery) -> Result<(Vec<UserResponse>, PaginationMeta), ApiException> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(15).clamp(1, 100);

    if let Some(raw_status) = filter.status.as_deref() {
        parse_user_status(Some(raw_status))?;
    }

    // Thay bằng query thực tế của Laravel Rust:
    // User::query()
    //   .when(filter.status, |q, s| q.where_eq("status", s))
    //   .when(filter.search, |q, kw| q.where_like("name", format!("%{kw}%")))
    //   .paginate(page, per_page)
    let users: Vec<User> = Vec::new();
    let total: u64 = 0;

    let items = users.into_iter().map(UserResponse::from).collect();
    let pagination = PaginationMeta::from_total(page, per_page, total);

    Ok((items, pagination))
}