use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan};
use sha2::{Digest, Sha256};

use crate::enums::{AuthGuard, TokenAbility};

#[model(table = "personal_access_tokens")]
pub struct PersonalAccessToken {
    pub id: u64,
    pub tokenable_type: String,
    pub tokenable_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub abilities: Option<String>,
    pub refresh_token_id: Option<u64>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PersonalAccessToken {
    pub fn hash_token(plain_secret: &str) -> String {
        hex::encode(Sha256::digest(plain_secret.as_bytes()))
    }

    pub fn abilities_list(&self) -> Vec<String> {
        let Some(raw) = self.abilities.as_deref() else {
            return Vec::new();
        };

        serde_json::from_str(raw).unwrap_or_default()
    }

    pub fn has_ability(&self, ability: TokenAbility) -> bool {
        let list = self.abilities_list();
        list.iter().any(|item| item == "*" || item == ability.as_str())
    }

    pub fn is_refresh_token(&self) -> bool {
        let list = self.abilities_list();
        list.len() == 1
            && list
                .first()
                .is_some_and(|item| item.as_str() == TokenAbility::RefreshToken.as_str())
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|exp| exp <= laravel::now().timestamp())
    }

    pub fn refresh_token_abilities() -> String {
        TokenAbility::RefreshToken.json_array()
    }

    pub fn access_token_abilities() -> String {
        TokenAbility::AccessApi.json_array()
    }
}

#[factory(PersonalAccessToken)]
pub struct PersonalAccessTokenFactory;

impl PersonalAccessTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PersonalAccessToken> {
        let secret = laravel::str::random(40);
        create!(PersonalAccessToken {
            tokenable_type: AuthGuard::User.morph_type().to_owned(),
            tokenable_id: 1_u64,
            name: fake.word(),
            token: PersonalAccessToken::hash_token(&secret),
            abilities: Some(TokenAbility::AccessApi.json_array()),
            expires_at: Some((laravel::now() + 60.minutes()).timestamp()),
        })
    }

    #[must_use]
    pub fn refresh_token(self) -> Self {
        self.state(|token, _| {
            token
                .abilities(Some(TokenAbility::RefreshToken.json_array()))
                .expires_at(Some((laravel::now() + 30.days()).timestamp()))
        })
    }
}
