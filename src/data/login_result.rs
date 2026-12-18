use super::{MfaChallenge, TokenPairData};

#[derive(Debug, Clone)]
pub enum LoginResult {
    Tokens(TokenPairData),
    Challenge(MfaChallenge),
}
