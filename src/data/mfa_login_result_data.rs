use super::TokenPairData;

#[derive(Debug, Clone)]
pub struct MfaLoginResultData {
    pub token_pair: TokenPairData,
    pub device_token: Option<String>,
}
