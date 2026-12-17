use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

pub const GAME_TICKET_AUDIENCE: &str = "toph-game";

#[derive(Debug, Error)]
pub enum TokenError {
    #[error("token encoding failed: {0}")]
    Encoding(String),
    #[error("invalid token")]
    Invalid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameTicketClaims {
    pub sub: String,
    pub server_id: String,
    pub jti: String,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn generate_opaque_token() -> String {
    let mut bytes = [0_u8; 32];
    bytes[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    bytes[16..].copy_from_slice(Uuid::new_v4().as_bytes());
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}

pub fn encode_hs256<T: Serialize>(claims: &T, key: &[u8]) -> Result<String, TokenError> {
    let encoding_key =
        EncodingKey::from_secret(key).map_err(|error| TokenError::Encoding(error.to_string()))?;
    encode(&Header::new(Algorithm::HS256), claims, &encoding_key)
        .map_err(|error| TokenError::Encoding(error.to_string()))
}

pub fn decode_hs256<T: DeserializeOwned>(
    token: &str,
    key: &[u8],
    audience: &str,
) -> Result<T, TokenError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_audience(&[audience]);
    validation.leeway = 15;
    let decoding_key = DecodingKey::from_secret(key).map_err(|_| TokenError::Invalid)?;
    decode::<T>(token, &decoding_key, &validation)
        .map(|data| data.claims)
        .map_err(|_| TokenError::Invalid)
}

pub fn issue_game_ticket(
    signing_key: &str,
    account_id: i64,
    server_id: &str,
    ttl_seconds: i64,
) -> Result<(String, String), TokenError> {
    let now = Utc::now();
    let expires_at: DateTime<Utc> = now + Duration::seconds(ttl_seconds.max(1));
    let claims = GameTicketClaims {
        sub: account_id.to_string(),
        server_id: server_id.to_string(),
        jti: Uuid::new_v4().to_string(),
        aud: GAME_TICKET_AUDIENCE.to_string(),
        iat: now.timestamp(),
        exp: expires_at.timestamp(),
    };
    let encoding_key = EncodingKey::from_secret(signing_key.as_bytes())
        .map_err(|error| TokenError::Encoding(error.to_string()))?;
    let token = encode(&Header::new(Algorithm::HS256), &claims, &encoding_key)
        .map_err(|error| TokenError::Encoding(error.to_string()))?;
    Ok((
        token,
        expires_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
    ))
}

pub fn verify_game_ticket(signing_key: &str, token: &str) -> Result<GameTicketClaims, TokenError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_audience(&[GAME_TICKET_AUDIENCE]);
    validation.leeway = 15;
    let decoding_key =
        DecodingKey::from_secret(signing_key.as_bytes()).map_err(|_| TokenError::Invalid)?;
    let data = decode::<GameTicketClaims>(token, &decoding_key, &validation)
        .map_err(|_| TokenError::Invalid)?;
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_tokens_are_random_and_hashed() {
        let first = generate_opaque_token();
        let second = generate_opaque_token();
        assert_ne!(first, second);
        assert_eq!(first.len(), 43);
        assert_eq!(hash_token(&first).len(), 64);
        assert_ne!(hash_token(&first), hash_token(&second));
    }

    #[test]
    fn game_ticket_roundtrips_and_validates_audience() {
        let (ticket, expires_at) =
            issue_game_ticket("secret-key-for-tests", 42, "alpha", 120).unwrap();
        let claims = verify_game_ticket("secret-key-for-tests", &ticket).unwrap();
        assert_eq!(claims.sub, "42");
        assert_eq!(claims.server_id, "alpha");
        assert_eq!(claims.aud, GAME_TICKET_AUDIENCE);
        assert!(expires_at.ends_with('Z'));
        assert!(verify_game_ticket("wrong-key-for-tests", &ticket).is_err());
    }

    #[test]
    fn expired_game_ticket_is_rejected() {
        let now = Utc::now().timestamp();
        let claims = GameTicketClaims {
            sub: "1".into(),
            server_id: "alpha".into(),
            jti: "j".into(),
            aud: GAME_TICKET_AUDIENCE.into(),
            iat: now - 1000,
            exp: now - 500,
        };
        let encoding_key = EncodingKey::from_secret(b"secret-key-for-tests").unwrap();
        let token = encode(&Header::new(Algorithm::HS256), &claims, &encoding_key).unwrap();
        assert!(verify_game_ticket("secret-key-for-tests", &token).is_err());
    }
}
