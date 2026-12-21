use laravel::model::update;

use crate::models::Manager;

pub async fn run(manager: &mut Manager, name: Option<&str>) -> laravel::Result<()> {
    if let Some(new_name) = name {
        update!(manager {
            name: new_name.to_owned()
        })
        .await?;
    }
    Ok(())
}
