use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct BoostOrder {
    pub id: Uuid,
    /// Absent when the listing was deleted
    pub property_id: Option<Uuid>,
    pub listing_name: String,
    /// In baht
    pub amount: i32,
    pub days: i16,
    /// waiting (for the slip), checking, rejected (send another slip), paid or cancelled
    pub status: String,
    /// What the admin wrote when they turned the slip down
    pub note: Option<String>,
    pub slip_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BoostPayment {
    pub order: BoostOrder,
    pub promptpay_id: String,
    /// The text for the QR code
    pub qr_payload: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct AdminBoostOrder {
    pub id: Uuid,
    pub listing_name: String,
    pub listing_slug: Option<String>,
    pub owner_name: Option<String>,
    pub owner_email: Option<String>,
    pub amount: i32,
    pub days: i16,
    pub status: String,
    pub note: Option<String>,
    /// The photo of the slip as a data URL
    pub slip: Option<String>,
    pub slip_at: Option<DateTime<Utc>>,
    pub decided_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct DecideBoostOrderRequest {
    /// The money arrived
    pub approve: bool,
    /// Needed when the slip is turned down
    #[validate(length(max = 500, message = "Note must be at most 500 characters"))]
    pub note: Option<String>,
}
