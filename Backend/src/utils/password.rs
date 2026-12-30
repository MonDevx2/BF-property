use crate::error::{AppError, AppResult};
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use std::sync::OnceLock;

const COMMON_PASSWORDS: &[&str] = &[
    "password",
    "password1",
    "password123",
    "12345678",
    "123456789",
    "qwerty123",
    "admin123",
    "letmein1",
    "welcome1",
];

fn dummy_hash() -> &'static str {
    static DUMMY: OnceLock<String> = OnceLock::new();
    DUMMY.get_or_init(|| {
        hash_password("BF-Dummy-Timing-Guard-99!")
            .unwrap_or_else(|_| "$argon2id$v=19$m=19456,t=2,p=1$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_string())
    })
}

pub fn validate_password_strength(password: &str, email: Option<&str>) -> AppResult<()> {
    let len = password.chars().count();
    if !(8..=128).contains(&len) {
        return Err(AppError::Validation(
            "Password must be 8-128 characters".to_string(),
            None,
        ));
    }
    let has_upper = password.bytes().any(|b| b.is_ascii_uppercase());
    let has_lower = password.bytes().any(|b| b.is_ascii_lowercase());
    let has_digit = password.bytes().any(|b| b.is_ascii_digit());
    if !has_upper || !has_lower || !has_digit {
        return Err(AppError::Validation(
            "Password must contain at least one uppercase letter, one lowercase letter, and one digit"
                .to_string(),
            None,
        ));
    }

    let lower = password.to_ascii_lowercase();
    if COMMON_PASSWORDS.contains(&lower.as_str()) {
        return Err(AppError::Validation(
            "Password is too common; please choose a stronger password".to_string(),
            None,
        ));
    }

    if let Some(em) = email {
        let em_lower = em.trim().to_ascii_lowercase();
        let local = em_lower.split('@').next().unwrap_or("");
        if (!em_lower.is_empty() && lower == em_lower) || (!local.is_empty() && lower == local) {
            return Err(AppError::Validation(
                "Password must not match your email address".to_string(),
                None,
            ));
        }
    }

    Ok(())
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hashing failed: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let parsed = match PasswordHash::new(hash) {
        Ok(h) => h,
        Err(_) => return false,
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub async fn hash_password_async(password: String) -> AppResult<String> {
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| AppError::Internal(format!("Password hash task failed: {e}")))?
}

pub async fn verify_password_async(password: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .unwrap_or(false)
}

pub async fn verify_dummy_async(password: String) {
    let d = dummy_hash().to_string();
    let _ = verify_password_async(password, d).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_password() {
        let hash = hash_password("SuperSecret123!").expect("hash should succeed");
        assert_ne!(hash, "SuperSecret123!");
        assert!(verify_password("SuperSecret123!", &hash));
        assert!(!verify_password("WrongPassword", &hash));
        assert!(!verify_password("SuperSecret123!", "invalid-hash"));
    }

    #[test]
    fn enforces_password_strength() {
        assert!(validate_password_strength("StrongPass1!", Some("user@example.com")).is_ok());
        assert!(validate_password_strength("short1A", None).is_err());
        assert!(validate_password_strength("alllowercase1", None).is_err());
        assert!(validate_password_strength("ALLUPPERCASE1", None).is_err());
        assert!(validate_password_strength("NoDigitsHere!", None).is_err());
        assert!(validate_password_strength("Password123", None).is_err());
        assert!(validate_password_strength("Alice123", Some("Alice123@example.com")).is_err());
    }
}
