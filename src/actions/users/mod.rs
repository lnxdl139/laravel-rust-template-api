pub mod create_user;
pub mod delete_user;
pub mod list_users;
pub mod update_user;

use crate::exceptions::ApiException;

pub(crate) fn parse_user_status(status: Option<&str>) -> Result<&'static str, ApiException> {
    match status {
        None | Some("active") => Ok("active"),
        Some("inactive") => Ok("inactive"),
        Some("suspended") => Ok("suspended"),
        Some(other) => Err(ApiException::bad_request(
            "invalid_user_status",
            format!("Trạng thái người dùng '{other}' không hợp lệ"),
        )),
    }
}