use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdminOverviewResponse {
    pub total_users: i64,
    pub verified_users: i64,
    pub total_properties: i64,
    pub sale_properties: i64,
    pub rent_properties: i64,
    pub verified_properties: i64,
    pub open_reports: i64,
    pub total_inquiries: i64,
    pub pending_appointments: i64,
    pub pending_reviews: i64,
    pub pending_applications: i64,
    /// Payment slips for boosts that wait for an admin
    pub pending_boosts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AdminUserItem {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub phone: Option<String>,
    pub role: String,
    pub is_verified_agent: bool,
    pub email_verified_at: Option<DateTime<Utc>>,
    pub last_sign_in_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub listing_count: i64,
    pub suspended_until: Option<DateTime<Utc>>,
    pub suspension_reason: Option<String>,
    pub license_no: Option<String>,
    /// Signs in with BF-HRM, which also decides the role
    pub is_hrm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AdminPropertyItem {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub property_type: i16,
    pub listing_intent: String,
    pub status: i16,
    pub price: i64,
    pub province: String,
    pub is_verified: bool,
    pub is_featured: bool,
    pub view_count: i64,
    pub owner_name: String,
    pub owner_email: String,
    pub owner_role: String,
    pub owner_email_verified: bool,
    pub owner_suspended: bool,
    pub review_status: String,
    pub review_note: Option<String>,
    /// Send this back with a review, so that it covers the version the reviewer read
    pub submitted_at: DateTime<Utc>,
    pub open_reports: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct AdminListQuery {
    pub search: Option<String>,
    pub verified: Option<bool>,
    pub status: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateUserRoleRequest {
    /// user, agent, agency_owner, moderator or admin
    #[validate(length(min = 4, max = 20))]
    pub role: String,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct ReviewPropertyRequest {
    pub approve: bool,
    /// Required when the listing is turned down; the owner reads it
    #[validate(length(max = 1000))]
    pub note: Option<String>,
    /// `submitted_at` of the version that was read. Required to approve.
    pub submitted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct SuspendUserRequest {
    /// 0 lifts the suspension. Moderators can set up to 30 days.
    #[validate(range(min = 0, max = 3650))]
    pub days: i64,
    #[validate(length(max = 500))]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct VerifyPropertyRequest {
    pub is_verified: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct FeaturePropertyRequest {
    pub is_featured: bool,
    pub days: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct VerifyAgentRequest {
    pub is_verified_agent: bool,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateChatReportRequest {
    #[validate(length(min = 2, max = 20))]
    pub status: String,
    #[validate(length(max = 500))]
    pub admin_note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateSystemSettingsRequest {
    pub maintenance: bool,
    pub announcement_active: bool,
    #[validate(length(
        max = 500,
        message = "announcement_text must not exceed 500 characters"
    ))]
    pub announcement_text: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpsertBankRateRequest {
    #[validate(length(min = 2, max = 24))]
    pub code: String,
    #[validate(length(min = 2, max = 120))]
    pub name_th: String,
    #[validate(length(min = 2, max = 120))]
    pub name_en: String,
    #[validate(length(max = 16))]
    pub brand_color: Option<String>,
    #[validate(range(min = 0.0, max = 25.0))]
    pub mrr_rate: f64,
    #[validate(range(min = 0.0, max = 25.0))]
    pub promo_rate_3y: f64,
    #[validate(range(min = 0.0, max = 25.0))]
    pub effective_rate: f64,
    #[validate(range(min = 10, max = 110))]
    pub max_ltv_percent: i32,
    #[validate(range(min = 1, max = 45))]
    pub max_term_years: i32,
    #[validate(length(max = 400))]
    pub note_th: Option<String>,
    #[validate(length(max = 400))]
    pub note_en: Option<String>,
    pub is_active: Option<bool>,
    #[validate(range(min = 0, max = 999))]
    pub sort_order: Option<i32>,
}

