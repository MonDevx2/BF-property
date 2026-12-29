use crate::config::Config;
use crate::dto::auth::{AuthResponse, LoginRequest, RegisterRequest};
use crate::error::{AppError, AppResult};
use crate::models::user::{UserProfile, UserRow};
use crate::services::user_service;
use crate::utils::jwt::{create_access_token, generate_opaque_token, hash_token};
use crate::utils::mailer::Mailer;
use crate::utils::password::{hash_password, verify_password};
use chrono::{Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

async fn issue_token_pair(
    pool: &PgPool,
    config: &Config,
    user: UserRow,
) -> AppResult<AuthResponse> {
    let access_token = create_access_token(
        user.id,
        &user.email,
        &user.role,
        &config.jwt_secret,
        config.jwt_access_expires_secs,
    )?;
    let refresh_token = generate_opaque_token();
    let refresh_hash = hash_token(&refresh_token);
    let expires_at = Utc::now() + Duration::days(config.jwt_refresh_expires_days);

    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)",
    )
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
    let existing: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(pool)
        .await?;
    if existing.is_some() {
        return Err(AppError::Conflict("Email is already registered".to_string()));
    }

    let password_hash = hash_password(&req.password)?;
    let user: UserRow = sqlx::query_as(
        r#"
        INSERT INTO users (email, password_hash, display_name, last_sign_in_at)
        VALUES ($1, $2, $3, NOW())
        RETURNING id, email, password_hash, display_name, photo_url, phone, gender, birthday,
                  role, last_sign_in_at, created_at, updated_at
        "#,
    )
    .bind(&email)
    .bind(&password_hash)
    .bind(req.display_name.trim())
    .fetch_one(pool)
    .await?;

    issue_token_pair(pool, config, user).await
}

pub async fn login(
    pool: &PgPool,
    config: &Config,
    req: LoginRequest,
) -> AppResult<AuthResponse> {
    let email = req.email.trim().to_ascii_lowercase();
    let user: Option<UserRow> = sqlx::query_as(
        r#"
        SELECT id, email, password_hash, display_name, photo_url, phone, gender, birthday,
               role, last_sign_in_at, created_at, updated_at
        FROM users WHERE email = $1
        "#,
    )
    .bind(&email)
    .fetch_optional(pool)
    .await?;

    let user = user.ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;
    if !verify_password(&req.password, &user.password_hash) {
        return Err(AppError::Unauthorized("Invalid email or password".to_string()));
    }

    let updated: UserRow = sqlx::query_as(
        r#"
        UPDATE users SET last_sign_in_at = NOW()
        WHERE id = $1
        RETURNING id, email, password_hash, display_name, photo_url, phone, gender, birthday,
                  role, last_sign_in_at, created_at, updated_at
        "#,
    )
    .bind(user.id)
    .fetch_one(pool)
    .await?;

    issue_token_pair(pool, config, updated).await
}

pub async fn refresh(
    pool: &PgPool,
    config: &Config,
    refresh_token: &str,
) -> AppResult<AuthResponse> {
    let token_hash = hash_token(refresh_token);
    let row: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT id, user_id FROM refresh_tokens
        WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > NOW()
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?;

    let (token_id, user_id) =
        row.ok_or_else(|| AppError::Unauthorized("Invalid or expired refresh token".to_string()))?;

    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE id = $1")
        .bind(token_id)
        .execute(pool)
        .await?;

    let user: UserRow = sqlx::query_as(
        r#"
        SELECT id, email, password_hash, display_name, photo_url, phone, gender, birthday,
               role, last_sign_in_at, created_at, updated_at
        FROM users WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    issue_token_pair(pool, config, user).await
}

pub async fn logout(pool: &PgPool, user_id: Uuid, refresh_token: Option<&str>) -> AppResult<()> {
    if let Some(tok) = refresh_token.filter(|s| !s.trim().is_empty()) {
        let token_hash = hash_token(tok.trim());
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND token_hash = $2",
        )
        .bind(user_id)
        .bind(token_hash)
        .execute(pool)
        .await?;
    } else {
        sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1")
            .bind(user_id)
            .execute(pool)
            .await?;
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
    let user: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&normalized)
        .fetch_optional(pool)
        .await?;

    let Some((user_id,)) = user else {
        // Avoid leaking whether an email is registered
        return Ok(None);
    };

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

    let body = format!(
        "We received a password reset request for your BF-property account.\n\n\
        Use this reset token within 1 hour:\n{raw_token}\n\n\
        If you did not request this, you can safely ignore this email."
    );
    mailer
        .send_email(&normalized, "BF-property Password Reset", &body)
        .await;

    if matches!(config.app_env.as_str(), "development" | "test") {
        Ok(Some(raw_token))
    } else {
        Ok(None)
    }
}

pub async fn reset_password(pool: &PgPool, token: &str, new_password: &str) -> AppResult<()> {
    let token_hash = hash_token(token.trim());
    let row: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT id, user_id FROM password_reset_tokens
        WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW()
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?;

    let (token_id, user_id) =
        row.ok_or_else(|| AppError::BadRequest("Invalid or expired reset token".to_string()))?;

    let new_hash = hash_password(new_password)?;
    let mut tx = pool.begin().await?;

    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(&new_hash)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE password_reset_tokens SET used_at = NOW() WHERE id = $1")
        .bind(token_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn change_password(
    pool: &PgPool,
    user_id: Uuid,
    current_password: &str,
    new_password: &str,
) -> AppResult<()> {
    let row: Option<(String,)> = sqlx::query_as("SELECT password_hash FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

    let (existing_hash,) =
        row.ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    if !verify_password(current_password, &existing_hash) {
        return Err(AppError::Unauthorized("Current password is incorrect".to_string()));
    }

    let new_hash = hash_password(new_password)?;
    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(&new_hash)
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(())
}
