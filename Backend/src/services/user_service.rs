use crate::dto::user::UpdateProfileRequest;
use crate::error::{AppError, AppResult};
use crate::models::user::{UserProfile, UserRow};
use crate::utils::upload::remove_local_upload_if_owned;
use chrono::NaiveDate;
use sqlx::PgPool;
use std::path::Path;
use uuid::Uuid;

pub async fn get_favorite_ids(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<Uuid>> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT property_id FROM favorites WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn get_profile(pool: &PgPool, user_id: Uuid) -> AppResult<UserProfile> {
    let row: UserRow = sqlx::query_as(
        r#"
        SELECT id, email, password_hash, display_name, photo_url, phone, gender, birthday,
               role, token_version, email_verified_at, bio, agency_name, license_no,
               is_verified_agent, response_rate, last_sign_in_at, created_at, updated_at
        FROM users WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let favorites = get_favorite_ids(pool, user_id).await?;
    Ok(UserProfile::from_row(row, favorites))
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateProfileRequest,
) -> AppResult<UserProfile> {
    let birthday = match req
        .birthday
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => Some(NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| {
            AppError::Validation("birthday must be formatted as YYYY-MM-DD".to_string(), None)
        })?),
        None => None,
    };
    let phone = req
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let bio = req.bio.unwrap_or_default().trim().to_string();
    let agency_name = req
        .agency_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let license_no = req
        .license_no
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let row: UserRow = sqlx::query_as(
        r#"
        UPDATE users
        SET display_name = $1, phone = $2, gender = $3, birthday = $4,
            bio = $5, agency_name = $6,
            -- An admin checked this number, so it stays while the account is a verified agent
            license_no = CASE WHEN is_verified_agent AND COALESCE(license_no, '') <> ''
                              THEN license_no ELSE $7 END
        WHERE id = $8
        RETURNING id, email, password_hash, display_name, photo_url, phone, gender, birthday,
                  role, token_version, email_verified_at, bio, agency_name, license_no,
                  is_verified_agent, response_rate, last_sign_in_at, created_at, updated_at
        "#,
    )
    .bind(req.display_name.trim())
    .bind(phone)
    .bind(req.gender)
    .bind(birthday)
    .bind(bio)
    .bind(agency_name)
    .bind(license_no)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let favorites = get_favorite_ids(pool, user_id).await?;
    Ok(UserProfile::from_row(row, favorites))
}

pub async fn update_avatar(
    pool: &PgPool,
    upload_dir: &Path,
    user_id: Uuid,
    new_photo_url: String,
) -> AppResult<UserProfile> {
    let old_url: Option<(Option<String>,)> =
        sqlx::query_as("SELECT photo_url FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;

    let row: UserRow = sqlx::query_as(
        r#"
        UPDATE users SET photo_url = $1
        WHERE id = $2
        RETURNING id, email, password_hash, display_name, photo_url, phone, gender, birthday,
                  role, token_version, email_verified_at, bio, agency_name, license_no,
                  is_verified_agent, response_rate, last_sign_in_at, created_at, updated_at
        "#,
    )
    .bind(&new_photo_url)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    if let Some((Some(prev),)) = old_url {
        remove_local_upload_if_owned(upload_dir, &prev).await;
    }

    let favorites = get_favorite_ids(pool, user_id).await?;
    Ok(UserProfile::from_row(row, favorites))
}
