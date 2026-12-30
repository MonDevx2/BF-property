use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct PropertyReport {
    pub id: Uuid,
    pub property_id: Uuid,
    pub reporter_user_id: Option<Uuid>,
    pub reporter_email: Option<String>,
    pub reason: String,
    pub details: String,
    pub status: String,
    pub admin_note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AdminReportItem {
    pub id: Uuid,
    pub property_id: Uuid,
    pub property_name: String,
    pub property_slug: String,
    pub owner_email: String,
    pub reporter_user_id: Option<Uuid>,
    pub reporter_email: Option<String>,
    pub reason: String,
    pub details: String,
    pub status: String,
    pub admin_note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
