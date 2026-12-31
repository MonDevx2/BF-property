use crate::config::Config;
use crate::dto::auth::{AuthResponse, LoginRequest, RegisterRequest};
use crate::error::{AppError, AppResult};
use crate::models::user::{UserProfile, UserRow};
use crate::services::notice::Lang;
use crate::services::{audit_service, user_service};
use crate::utils::jwt::{create_access_token, generate_opaque_token, hash_token};
use crate::utils::mailer::{Letter, Mailer};
use crate::utils::password::{
    hash_password_async, validate_password_strength, verify_dummy_async, verify_password_async,
};
use chrono::{DateTime, Duration, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const MAX_FAILED_LOGIN_ATTEMPTS: i32 = 5;
const LOCKOUT_MINUTES: i64 = 15;

/// Every sign-in and refresh passes here. Suspending an account also ends its open sessions.
pub async fn ensure_not_suspended(pool: &PgPool, user_id: Uuid) -> AppResult<()> {
    let until: Option<DateTime<Utc>> =
        sqlx::query_scalar("SELECT suspended_until FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?
            .flatten();
    match until {
        Some(t) if t > Utc::now() => Err(AppError::Forbidden(format!(
            "This account is suspended until {}",
            t.format("%Y-%m-%d %H:%M UTC")
        ))),
        _ => Ok(()),
    }
}

/// For a person whose identity something else already proved
pub(crate) async fn open_session(
    pool: &PgPool,
    config: &Config,
    user_id: Uuid,
) -> AppResult<AuthResponse> {
    let user: UserRow = sqlx::query_as(
        r#"
        UPDATE users SET last_sign_in_at = NOW() WHERE id = $1
        RETURNING id, email, password_hash, display_name, photo_url, phone, gender, birthday,
                  role, token_version, email_verified_at, bio, agency_name, license_no, is_verified_agent, response_rate, last_sign_in_at, created_at, updated_at
        "#,
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    issue_token_pair(pool, config, user).await
}

async fn issue_token_pair(
    pool: &PgPool,
    config: &Config,
    user: UserRow,
) -> AppResult<AuthResponse> {
    ensure_not_suspended(pool, user.id).await?;
    let access_token = create_access_token(
        user.id,
        &user.email,
        &user.role,
        user.token_version,
        &config.jwt_secret,
        config.jwt_access_expires_secs,
    )?;
    let refresh_token = generate_opaque_token();
    let refresh_hash = hash_token(&refresh_token);
    let expires_at = Utc::now() + Duration::days(config.jwt_refresh_expires_days);

    sqlx::query("INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(user.id)
        .bind(refresh_hash)
        .bind(expires_at)
        .execute(pool)
        .await?;

    let favorites = user_service::get_favorite_ids(pool, user.id).await?;
    Ok(AuthResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: config.jwt_access_expires_secs,
        user: UserProfile::from_row(user, favorites),
    })
}

pub async fn register(
    pool: &PgPool,
    config: &Config,
    req: RegisterRequest,
) -> AppResult<AuthResponse> {
    let email = req.email.trim().to_ascii_lowercase();
    validate_password_strength(&req.password, Some(&email))?;

    let existing: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(pool)
        .await?;
    if existing.is_some() {
        return Err(AppError::Conflict(
            "Email is already registered".to_string(),
        ));
    }

    let password_hash = hash_password_async(req.password).await?;
    let user: UserRow = sqlx::query_as(
        r#"
        INSERT INTO users (email, password_hash, display_name, last_sign_in_at)
        VALUES ($1, $2, $3, NOW())
        RETURNING id, email, password_hash, display_name, photo_url, phone, gender, birthday,
                  role, token_version, email_verified_at, bio, agency_name, license_no, is_verified_agent, response_rate, last_sign_in_at, created_at, updated_at
        "#,
    )
    .bind(&email)
    .bind(&password_hash)
    .bind(req.display_name.trim())
    .fetch_one(pool)
    .await?;

    audit_service::log_security_event(
        pool,
        Some(user.id),
        Some(&user.email),
        "user_register",
        Some("user"),
        Some(&user.id.to_string()),
        json!({}),
    )
    .await;

    issue_token_pair(pool, config, user).await
}

pub async fn login(pool: &PgPool, config: &Config, req: LoginRequest) -> AppResult<AuthResponse> {
    let email = req.email.trim().to_ascii_lowercase();

    #[derive(sqlx::FromRow)]
    struct LoginRow {
        id: Uuid,
        password_hash: String,
        failed_login_attempts: i32,
        locked_until: Option<DateTime<Utc>>,
    }

    let row: Option<LoginRow> = sqlx::query_as(
        r#"
        SELECT id, password_hash, failed_login_attempts, locked_until
        FROM users WHERE email = $1
        "#,
    )
    .bind(&email)
    .fetch_optional(pool)
    .await?;

    let Some(login_row) = row else {
        // Equalize timing to mitigate user enumeration.
        verify_dummy_async(req.password).await;
        audit_service::log_security_event(
            pool,
            None,
            Some(&email),
            "login_failed",
            Some("user"),
            None,
            json!({ "reason": "unknown_email" }),
        )
        .await;
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    };

    if let Some(until) = login_row.locked_until {
        if until > Utc::now() {
            return Err(AppError::RateLimited(
                "Account temporarily locked due to too many failed login attempts. Try again later."
                    .to_string(),
            ));
        }
    }

    let ok = verify_password_async(req.password, login_row.password_hash).await;
    if !ok {
        let next_attempts = if login_row
            .locked_until
            .map(|u| u <= Utc::now())
            .unwrap_or(false)
        {
            1
        } else {
            login_row.failed_login_attempts.saturating_add(1)
        };

        if next_attempts >= MAX_FAILED_LOGIN_ATTEMPTS {
            let lock_until = Utc::now() + Duration::minutes(LOCKOUT_MINUTES);
            let _ = sqlx::query(
                "UPDATE users SET failed_login_attempts = $1, locked_until = $2 WHERE id = $3",
            )
            .bind(next_attempts)
            .bind(lock_until)
            .bind(login_row.id)
            .execute(pool)
            .await;
            audit_service::log_security_event(
                pool,
                Some(login_row.id),
                Some(&email),
                "login_locked",
                Some("user"),
                Some(&login_row.id.to_string()),
                json!({ "attempts": next_attempts, "lockout_minutes": LOCKOUT_MINUTES }),
            )
            .await;
        } else {
            let _ = sqlx::query("UPDATE users SET failed_login_attempts = $1 WHERE id = $2")
                .bind(next_attempts)
                .bind(login_row.id)
                .execute(pool)
                .await;
            audit_service::log_security_event(
                pool,
                Some(login_row.id),
                Some(&email),
                "login_failed",
                Some("user"),
                Some(&login_row.id.to_string()),
                json!({ "attempts": next_attempts }),
            )
            .await;
        }
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }

    let updated: UserRow = sqlx::query_as(
        r#"
        UPDATE users
        SET last_sign_in_at = NOW(), failed_login_attempts = 0, locked_until = NULL
        WHERE id = $1
        RETURNING id, email, password_hash, display_name, photo_url, phone, gender, birthday,
                  role, token_version, email_verified_at, bio, agency_name, license_no, is_verified_agent, response_rate, last_sign_in_at, created_at, updated_at
        "#,
    )
    .bind(login_row.id)
    .fetch_one(pool)
    .await?;

    audit_service::log_security_event(
        pool,
        Some(updated.id),
        Some(&updated.email),
        "login_success",
        Some("user"),
        Some(&updated.id.to_string()),
        json!({}),
    )
    .await;

    issue_token_pair(pool, config, updated).await
}

pub async fn refresh(
    pool: &PgPool,
    config: &Config,
    refresh_token: &str,
) -> AppResult<AuthResponse> {
    let token_hash = hash_token(refresh_token.trim());

    // Atomic single-use rotation to prevent concurrent replay races.
    let rotated: Option<(Uuid,)> = sqlx::query_as(
        r#"
        UPDATE refresh_tokens
        SET revoked_at = NOW()
        WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > NOW()
        RETURNING user_id
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?;

    let user_id = match rotated {
        Some((uid,)) => uid,
        None => {
            // Detect reuse of an already-revoked refresh token (possible theft).
            let reused: Option<(Uuid,)> = sqlx::query_as(
                "SELECT user_id FROM refresh_tokens WHERE token_hash = $1 AND revoked_at IS NOT NULL",
            )
            .bind(&token_hash)
            .fetch_optional(pool)
            .await?;

            if let Some((victim_id,)) = reused {
                let mut tx = pool.begin().await?;
                let _ = sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL")
                    .bind(victim_id)
                    .execute(&mut *tx)
                    .await;
                let _ =
                    sqlx::query("UPDATE users SET token_version = token_version + 1 WHERE id = $1")
                        .bind(victim_id)
                        .execute(&mut *tx)
                        .await;
                let _ = tx.commit().await;

                audit_service::log_security_event(
                    pool,
                    Some(victim_id),
                    None,
                    "refresh_token_reuse_detected",
                    Some("user"),
                    Some(&victim_id.to_string()),
                    json!({ "action": "all_sessions_revoked" }),
                )
                .await;
                return Err(AppError::Unauthorized(
                    "Session compromised; please sign in again".to_string(),
                ));
            }
            return Err(AppError::Unauthorized(
                "Invalid or expired refresh token".to_string(),
            ));
        }
    };

    let user: UserRow = sqlx::query_as(
        r#"
        SELECT id, email, password_hash, display_name, photo_url, phone, gender, birthday,
               role, token_version, email_verified_at, bio, agency_name, license_no, is_verified_agent, response_rate, last_sign_in_at, created_at, updated_at
        FROM users WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Account no longer exists".to_string()))?;

    issue_token_pair(pool, config, user).await
}

pub async fn logout(
    pool: &PgPool,
    user_id: Option<Uuid>,
    refresh_token: Option<&str>,
) -> AppResult<()> {
    let cleaned_tok = refresh_token.map(str::trim).filter(|s| !s.is_empty());

    match (user_id, cleaned_tok) {
        (Some(uid), Some(tok)) => {
            let token_hash = hash_token(tok);
            sqlx::query(
                "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND token_hash = $2",
            )
            .bind(uid)
            .bind(token_hash)
            .execute(pool)
            .await?;
        }
        (None, Some(tok)) => {
            let token_hash = hash_token(tok);
            sqlx::query(
                "UPDATE refresh_tokens SET revoked_at = NOW() WHERE token_hash = $1 AND revoked_at IS NULL",
            )
            .bind(token_hash)
            .execute(pool)
            .await?;
        }
        (Some(uid), None) => {
            // Logout all devices: revoke all refresh tokens AND bump token_version.
            let mut tx = pool.begin().await?;
            sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL")
                .bind(uid)
                .execute(&mut *tx)
                .await?;
            sqlx::query("UPDATE users SET token_version = token_version + 1 WHERE id = $1")
                .bind(uid)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
        }
        (None, None) => {
            return Err(AppError::Unauthorized(
                "Authorization token or refresh_token required".to_string(),
            ));
        }
    }
    Ok(())
}

pub async fn forgot_password(
    pool: &PgPool,
    config: &Config,
    mailer: &Mailer,
    email: &str,
) -> AppResult<Option<String>> {
    let normalized = email.trim().to_ascii_lowercase();
    let user: Option<(Uuid, String)> =
        // Staff from BF-HRM have no password here, and a new one would get around BF-HRM
        sqlx::query_as("SELECT id, locale FROM users WHERE email = $1 AND hrm_employee_id IS NULL")
            .bind(&normalized)
            .fetch_optional(pool)
            .await?;

    let Some((user_id, locale)) = user else {
        return Ok(None);
    };

    // Invalidate previous unused reset tokens for this account.
    let _ = sqlx::query(
        "UPDATE password_reset_tokens SET used_at = NOW() WHERE user_id = $1 AND used_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await;

    let raw_token = generate_opaque_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = Utc::now() + Duration::hours(1);

    sqlx::query(
        "INSERT INTO password_reset_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;

    // After the # so that the token stays out of server logs and of the Referer header
    let lang = Lang::of(&locale);
    mailer.send_soon(
        &normalized,
        Letter {
            subject: lang
                .pick("BF-property: ตั้งรหัสผ่านใหม่", "BF-property: Set a new password")
                .to_string(),
            paragraphs: vec![lang
                .pick(
                    "มีการขอตั้งรหัสผ่านใหม่ให้บัญชีนี้ กดปุ่มด้านล่างเพื่อตั้งรหัสผ่าน ลิงก์ใช้ได้ 1 ชั่วโมงและใช้ได้ครั้งเดียว",
                    "Someone asked to set a new password for this account. The button below opens the page. It works once, for 1 hour.",
                )
                .to_string()],
            button: Some((
                lang.pick("ตั้งรหัสผ่านใหม่", "Set a new password").to_string(),
                format!("/auth/reset-password#token={raw_token}"),
            )),
            small_print: Some(
                lang.pick(
                    "ถ้าคุณไม่ได้ขอ ไม่ต้องทำอะไร รหัสผ่านเดิมยังใช้ได้",
                    "If this was not you, do nothing. Your password stays the same.",
                )
                .to_string(),
            ),
            ..Letter::default()
        },
    );

    audit_service::log_security_event(
        pool,
        Some(user_id),
        Some(&normalized),
        "password_reset_requested",
        Some("user"),
        Some(&user_id.to_string()),
        json!({}),
    )
    .await;

    // Only for local work without a mail server. With one, the token travels by email alone.
    if matches!(config.app_env.as_str(), "development" | "test") && !mailer.is_configured() {
        Ok(Some(raw_token))
    } else {
        Ok(None)
    }
}

pub async fn reset_password(pool: &PgPool, token: &str, new_password: &str) -> AppResult<()> {
    validate_password_strength(new_password, None)?;
    let token_hash = hash_token(token.trim());
    let new_hash = hash_password_async(new_password.to_string()).await?;

    let mut tx = pool.begin().await?;
    let consumed: Option<(Uuid,)> = sqlx::query_as(
        r#"
        UPDATE password_reset_tokens
        SET used_at = NOW()
        WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW()
        RETURNING user_id
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?;

    let (user_id,) = consumed
        .ok_or_else(|| AppError::BadRequest("Invalid or expired reset token".to_string()))?;

    sqlx::query(
        "UPDATE users SET password_hash = $1, token_version = token_version + 1, failed_login_attempts = 0, locked_until = NULL WHERE id = $2",
    )
    .bind(&new_hash)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    audit_service::log_security_event(
        pool,
        Some(user_id),
        None,
        "password_reset_completed",
        Some("user"),
        Some(&user_id.to_string()),
        json!({}),
    )
    .await;

    Ok(())
}

pub async fn change_password(
    pool: &PgPool,
    user_id: Uuid,
    user_email: &str,
    current_password: &str,
    new_password: &str,
) -> AppResult<()> {
    validate_password_strength(new_password, Some(user_email))?;

    let row: Option<(String,)> = sqlx::query_as("SELECT password_hash FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

    let (existing_hash,) = row.ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    if !verify_password_async(current_password.to_string(), existing_hash).await {
        return Err(AppError::Unauthorized(
            "Current password is incorrect".to_string(),
        ));
    }

    let new_hash = hash_password_async(new_password.to_string()).await?;
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE users SET password_hash = $1, token_version = token_version + 1 WHERE id = $2",
    )
    .bind(&new_hash)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    audit_service::log_security_event(
        pool,
        Some(user_id),
        Some(user_email),
        "password_changed",
        Some("user"),
        Some(&user_id.to_string()),
        json!({}),
    )
    .await;

    Ok(())
}

pub async fn request_email_verification(
    pool: &PgPool,
    config: &Config,
    mailer: &Mailer,
    user_id: Uuid,
    email: &str,
) -> AppResult<Option<String>> {
    let account: Option<(bool, String)> =
        sqlx::query_as("SELECT email_verified_at IS NOT NULL, locale FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    let Some((false, locale)) = account else {
        return Ok(None);
    };

    // Invalidate previous unused verification tokens for this user.
    let _ = sqlx::query(
        "UPDATE email_verification_tokens SET used_at = NOW() WHERE user_id = $1 AND used_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await;

    let raw_token = generate_opaque_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = Utc::now() + Duration::hours(24);

    sqlx::query(
        "INSERT INTO email_verification_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;

    let lang = Lang::of(&locale);
    mailer.send_soon(
        email,
        Letter {
            subject: lang
                .pick("BF-property: ยืนยันอีเมลของคุณ", "BF-property: Confirm your email")
                .to_string(),
            paragraphs: vec![lang
                .pick(
                    "กดปุ่มด้านล่างเพื่อยืนยันว่าอีเมลนี้เป็นของคุณ ลิงก์ใช้ได้ 24 ชั่วโมง",
                    "Press the button below to confirm that this email is yours. It works for 24 hours.",
                )
                .to_string()],
            button: Some((
                lang.pick("ยืนยันอีเมล", "Confirm email").to_string(),
                format!("/auth/verify-email#token={raw_token}"),
            )),
            small_print: Some(
                lang.pick(
                    "ถ้าคุณไม่ได้สมัคร BF-property ไม่ต้องทำอะไร",
                    "If you did not sign up at BF-property, do nothing.",
                )
                .to_string(),
            ),
            ..Letter::default()
        },
    );

    if matches!(config.app_env.as_str(), "development" | "test") && !mailer.is_configured() {
        Ok(Some(raw_token))
    } else {
        Ok(None)
    }
}

pub async fn verify_email(pool: &PgPool, token: &str) -> AppResult<()> {
    let token_hash = hash_token(token.trim());
    let mut tx = pool.begin().await?;
    let consumed: Option<(Uuid,)> = sqlx::query_as(
        r#"
        UPDATE email_verification_tokens
        SET used_at = NOW()
        WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW()
        RETURNING user_id
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?;

    let (user_id,) = consumed
        .ok_or_else(|| AppError::BadRequest("Invalid or expired verification token".to_string()))?;

    sqlx::query("UPDATE users SET email_verified_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
