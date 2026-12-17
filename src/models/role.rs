use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "roles")]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub guard_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "permissions")]
pub struct Permission {
    pub id: u64,
    pub name: String,
    pub guard_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
