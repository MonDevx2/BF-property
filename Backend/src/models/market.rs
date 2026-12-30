use crate::models::property::PropertyDto;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentSummary {
    pub id: Uuid,
    pub display_name: String,
    pub photo_url: Option<String>,
    pub bio: String,
    pub agency_name: Option<String>,
    pub license_no: Option<String>,
    pub is_verified_agent: bool,
    pub response_rate: i16,
    pub listing_count: i64,
    pub verified_listings: i64,
    pub total_views: i64,
    pub avg_rating: f64,
    pub review_count: i64,
    pub member_since: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentProfileStats {
    pub total_listings: i64,
    pub verified_listings: i64,
    pub featured_listings: i64,
    pub total_views: i64,
    pub avg_price: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentProfileResponse {
    pub agent: AgentSummary,
    pub stats: AgentProfileStats,
    pub properties: Vec<PropertyDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MarketStatsResponse {
    pub property_id: Uuid,
    pub listing_intent: String,
    pub property_type: i16,
    pub province: String,
    pub district: String,
    pub property_price_per_unit: f64,
    pub district_avg_per_unit: f64,
    pub province_avg_per_unit: f64,
    pub area_avg_per_unit: f64,
    pub comparable_count: i64,
    pub diff_percent_vs_area: f64,
    pub price_position: String,
    pub estimated_min_price: i64,
    pub estimated_mid_price: i64,
    pub estimated_max_price: i64,
    pub used_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PriceEstimateResponse {
    pub province: String,
    pub district: String,
    pub property_type: i16,
    pub listing_intent: String,
    pub property_size: f64,
    pub avg_price_per_unit: f64,
    pub comparable_count: i64,
    pub estimated_min_price: i64,
    pub estimated_mid_price: i64,
    pub estimated_max_price: i64,
    pub used_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct BankInterestRate {
    pub id: Uuid,
    pub code: String,
    pub name_th: String,
    pub name_en: String,
    pub brand_color: String,
    pub mrr_rate: f64,
    pub promo_rate_3y: f64,
    pub effective_rate: f64,
    pub max_ltv_percent: i32,
    pub max_term_years: i32,
    pub note_th: String,
    pub note_en: String,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentReviewDto {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub reviewer_id: Uuid,
    pub reviewer_name: String,
    pub reviewer_photo_url: Option<String>,
    pub property_id: Option<Uuid>,
    pub property_name: Option<String>,
    pub rating: i16,
    pub comment: String,
    pub is_verified_interaction: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentReviewsResponse {
    pub agent_id: Uuid,
    pub avg_rating: f64,
    pub review_count: i64,
    pub can_review: bool,
    pub items: Vec<AgentReviewDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct PriceHistoryPoint {
    pub id: Uuid,
    pub property_id: Uuid,
    pub price: i64,
    pub note: String,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentLeadDto {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub property_id: Option<Uuid>,
    pub property_name: Option<String>,
    pub property_slug: Option<String>,
    pub contact_user_id: Option<Uuid>,
    pub chat_room_id: Option<Uuid>,
    pub contact_name: String,
    pub contact_phone: String,
    pub contact_email: String,
    pub stage: String,
    pub budget: Option<i64>,
    pub notes: String,
    pub next_follow_up: Option<chrono::NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CalendarEventDto {
    pub id: String,
    pub source: String,
    pub title: String,
    pub date: String,
    pub time_label: String,
    pub status: String,
    pub property_id: Option<Uuid>,
    pub property_name: Option<String>,
    pub counterparty_name: String,
    pub note: String,
}

