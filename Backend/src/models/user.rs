use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub display_name: String,
    pub photo_url: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<i16>,
    pub birthday: Option<NaiveDate>,
    pub role: String,
    pub token_version: i32,
    pub email_verified_at: Option<DateTime<Utc>>,
    pub bio: String,
    pub agency_name: Option<String>,
    pub license_no: Option<String>,
    pub is_verified_agent: bool,
    pub response_rate: i16,
    pub last_sign_in_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserProfile {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub photo_url: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<i16>,
    pub birthday: Option<String>,
    pub role: String,
    pub email_verified_at: Option<DateTime<Utc>>,
    pub bio: String,
    pub agency_name: Option<String>,
    pub license_no: Option<String>,
    pub is_verified_agent: bool,
    pub response_rate: i16,
    pub last_sign_in_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub favorite_ids: Vec<Uuid>,
}

impl UserProfile {
    pub fn from_row(row: UserRow, favorite_ids: Vec<Uuid>) -> Self {
        Self {
            id: row.id,
            email: row.email,
            display_name: row.display_name,
            photo_url: row.photo_url,
            phone: row.phone,
            gender: row.gender,
            birthday: row.birthday.map(|d| d.format("%Y-%m-%d").to_string()),
            role: row.role,
            email_verified_at: row.email_verified_at,
            bio: row.bio,
            agency_name: row.agency_name,
            license_no: row.license_no,
            is_verified_agent: row.is_verified_agent,
            response_rate: row.response_rate,
            last_sign_in_at: row.last_sign_in_at,
            created_at: row.created_at,
            favorite_ids,
        }
    }
}
