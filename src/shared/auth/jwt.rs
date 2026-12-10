use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::error::AppError;
use crate::shared::role::Role;

pub const ISSUER: &str = "siaga-sampah-service";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// User id (`users.id`).
    pub sub: String,
    pub role: Role,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_id: Option<Uuid>,
    /// Token id, useful for a future revocation list.
    pub jti: String,
    pub iat: i64,
    pub exp: i64,
    pub iss: String,
}

impl Claims {
    pub fn new(
        user_id: Uuid,
        role: Role,
        area_id: Option<Uuid>,
        now: DateTime<Utc>,
        ttl_seconds: i64,
    ) -> Self {
        let issued_at = now.timestamp();

        Self {
            sub: user_id.to_string(),
            role,
            area_id,
            jti: Uuid::new_v4().to_string(),
            iat: issued_at,
            exp: issued_at + ttl_seconds,
            iss: ISSUER.to_owned(),
        }
    }

    pub fn user_id(&self) -> Result<Uuid, AppError> {
        Uuid::parse_str(&self.sub).map_err(|_| AppError::Unauthorized)
    }
}

pub fn encode_token(claims: &Claims, secret: &str) -> Result<String, AppError> {
    let key = EncodingKey::from_secret(secret.as_bytes()).map_err(|error| {
        tracing::error!(%error, "invalid JWT signing secret");
        AppError::Unexpected(anyhow::anyhow!("invalid JWT signing secret"))
    })?;

    encode(&Header::new(Algorithm::HS256), claims, &key).map_err(|error| {
        tracing::error!(%error, "failed to encode JWT");
        AppError::Unexpected(anyhow::anyhow!("failed to encode JWT"))
    })
}

pub fn decode_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    let key = DecodingKey::from_secret(secret.as_bytes()).map_err(|error| {
        tracing::error!(%error, "invalid JWT verification secret");
        AppError::Unexpected(anyhow::anyhow!("invalid JWT verification secret"))
    })?;

    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[ISSUER]);
    validation.validate_aud = false;

    decode::<Claims>(token, &key, &validation)
        .map(|data| data.claims)
        .map_err(|error| {
            tracing::debug!(%error, "rejected JWT");
            AppError::Unauthorized
        })
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, Utc};
    use uuid::Uuid;

    use super::{Claims, ISSUER, decode_token, encode_token};
    use crate::shared::role::Role;

    const SECRET: &str = "test-secret-that-is-long-enough-for-hmac";

    #[test]
    fn roundtrips_claims() {
        let user_id = Uuid::new_v4();
        let claims = Claims::new(user_id, Role::Leader, None, Utc::now(), 3_600);
        let token = encode_token(&claims, SECRET).expect("encode");
        let decoded = decode_token(&token, SECRET).expect("decode");

        assert_eq!(decoded.user_id().expect("user id"), user_id);
        assert_eq!(decoded.role, Role::Leader);
        assert_eq!(decoded.iss, ISSUER);
    }

    #[test]
    fn rejects_expired_tokens() {
        let claims = Claims::new(
            Uuid::new_v4(),
            Role::Admin,
            None,
            Utc::now() - Duration::hours(2),
            3_600,
        );
        let token = encode_token(&claims, SECRET).expect("encode");

        assert!(decode_token(&token, SECRET).is_err());
    }

    #[test]
    fn rejects_a_tampered_token() {
        let claims = Claims::new(Uuid::new_v4(), Role::Resident, None, Utc::now(), 3_600);
        let token = encode_token(&claims, SECRET).expect("encode");

        assert!(decode_token(&format!("{token}x"), SECRET).is_err());
    }

    #[test]
    fn rejects_a_wrong_issuer() {
        let mut claims = Claims::new(Uuid::new_v4(), Role::Admin, None, Utc::now(), 3_600);
        claims.iss = "someone-else".to_owned();
        let token = encode_token(&claims, SECRET).expect("encode");

        assert!(decode_token(&token, SECRET).is_err());
    }
}
