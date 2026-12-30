use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ContactInquiry {
    pub id: Uuid,
    pub property_id: Uuid,
    pub sender_user_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub message: String,
    pub preferred_date: Option<NaiveDate>,
    pub preferred_time: Option<String>,
    pub appointment_status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct InquiryThreadSummary {
    pub id: Uuid,
    pub property_id: Uuid,
    pub property_name: String,
    pub property_slug: String,
    pub sender_user_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub message: String,
    pub preferred_date: Option<NaiveDate>,
    pub preferred_time: Option<String>,
    pub appointment_status: String,
    pub reply_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct InquiryReply {
    pub id: Uuid,
    pub inquiry_id: Uuid,
    pub sender_user_id: Option<Uuid>,
    pub sender_name: String,
    pub sender_role: String,
    pub message: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MyInquiriesResponse {
    pub received: Vec<InquiryThreadSummary>,
    pub sent: Vec<InquiryThreadSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Subscription {
    pub id: Uuid,
    pub email: String,
    pub subscribed_at: DateTime<Utc>,
}
