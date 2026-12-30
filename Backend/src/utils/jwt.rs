use crate::error::{AppError, AppResult};
use chrono::Utc;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const JWT_ISSUER: &str = "bf-property-api";
pub const JWT_AUDIENCE: &str = "bf-property";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: String,
    pub tv: i32,
    pub iss: String,
    pub aud: String,
    pub jti: String,
    pub iat: usize,
    pub exp: usize,
}

pub fn create_access_token(
    user_id: Uuid,
    email: &str,
    role: &str,
    token_version: i32,
    secret: &str,
    expires_secs: i64,
) -> AppResult<String> {
    let now = Utc::now().timestamp();
    let exp = now + expires_secs;
    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        role: role.to_string(),
        tv: token_version,
        iss: JWT_ISSUER.to_string(),
        aud: JWT_AUDIENCE.to_string(),
        jti: Uuid::new_v4().to_string(),
        iat: now.max(0) as usize,
        exp: exp.max(0) as usize,
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT sign failed: {e}")))
}

pub fn verify_access_token(token: &str, secret: &str) -> AppResult<Claims> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[JWT_ISSUER]);
    validation.set_audience(&[JWT_AUDIENCE]);
    validation.leeway = 5;
    validation.validate_exp = true;

    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::Unauthorized("Invalid or expired access token".to_string()))?;
    Ok(data.claims)
}

pub fn generate_opaque_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_verifies_jwt() {
        let uid = Uuid::new_v4();
        let secret = "this-is-a-secure-test-secret-key-32bytes!";
        let token = create_access_token(uid, "a@b.com", "user", 3, secret, 3600).unwrap();
        let claims = verify_access_token(&token, secret).unwrap();
        assert_eq!(claims.sub, uid.to_string());
        assert_eq!(claims.email, "a@b.com");
        assert_eq!(claims.role, "user");
        assert_eq!(claims.tv, 3);
        assert_eq!(claims.iss, JWT_ISSUER);
        assert_eq!(claims.aud, JWT_AUDIENCE);
        assert!(!claims.jti.is_empty());
    }

    #[test]
    fn rejects_wrong_secret_expired_and_bad_iss_aud() {
        let uid = Uuid::new_v4();
        let token = create_access_token(uid, "a@b.com", "user", 1, "secret-1", 3600).unwrap();
        assert!(verify_access_token(&token, "secret-2").is_err());

        let expired = create_access_token(uid, "a@b.com", "user", 1, "secret-1", -120).unwrap();
        assert!(verify_access_token(&expired, "secret-1").is_err());

        let wrong_iss = Claims {
            sub: uid.to_string(),
            email: "a@b.com".into(),
            role: "admin".into(),
            tv: 1,
            iss: "evil-issuer".into(),
            aud: JWT_AUDIENCE.into(),
            jti: Uuid::new_v4().to_string(),
            iat: 1,
            exp: (Utc::now().timestamp() + 3600) as usize,
        };
        let bad_tok = encode(
            &Header::new(Algorithm::HS256),
            &wrong_iss,
            &EncodingKey::from_secret(b"secret-1"),
        )
        .unwrap();
        assert!(verify_access_token(&bad_tok, "secret-1").is_err());
    }

    #[test]
    fn generates_and_hashes_opaque_tokens() {
        let t1 = generate_opaque_token();
        let t2 = generate_opaque_token();
        assert_eq!(t1.len(), 64);
        assert_ne!(t1, t2);
        assert_eq!(hash_token(&t1), hash_token(&t1));
        assert_ne!(hash_token(&t1), hash_token(&t2));
    }
}
