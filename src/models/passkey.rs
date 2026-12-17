use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::User;

#[model(table = "passkeys")]
pub struct Passkey {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub credential_id: String,
    #[serde(skip)]
    pub credential: serde_json::Value,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Passkey {
    pub fn authenticator(&self) -> Option<String> {
        self.credential
            .get("authenticator")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
    }
}

#[factory(Passkey)]
pub struct PasskeyFactory;

impl PasskeyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Passkey> {
        create!(Passkey {
            user: User::factory(),
            name: fake.word(),
            credential_id: laravel::str::random(32),
            credential: json!({
                "public_key_x": "",
                "public_key_y": "",
                "sign_count": 0,
                "transports": ["internal"]
            }),
        })
    }
}
