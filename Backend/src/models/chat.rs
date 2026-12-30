use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChatRoomSummary {
    pub id: Uuid,
    pub property_id: Uuid,
    pub property_name: String,
    pub property_slug: String,
    pub property_image: Option<String>,
    pub property_price: i64,
    pub listing_intent: String,
    pub buyer_id: Uuid,
    pub seller_id: Uuid,
    pub counterpart_id: Uuid,
    pub counterpart_name: String,
    pub counterpart_avatar: Option<String>,
    pub counterpart_role: String,
    pub counterpart_online: bool,
    pub is_blocked_by_me: bool,
    pub is_blocked_by_counterpart: bool,
    pub last_message_preview: String,
    pub last_message_at: DateTime<Utc>,
    pub unread_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ChatMessageDto {
    pub id: Uuid,
    pub room_id: Uuid,
    pub sender_id: Uuid,
    pub sender_name: String,
    pub message_type: String,
    pub body: String,
    pub metadata: Value,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChatRoomsListResponse {
    pub rooms: Vec<ChatRoomSummary>,
    pub total_unread: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct BlockedUserItem {
    pub blocked_id: Uuid,
    pub display_name: String,
    pub photo_url: Option<String>,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ChatReportItem {
    pub id: Uuid,
    pub room_id: Uuid,
    pub reporter_id: Uuid,
    pub reporter_name: String,
    pub reported_user_id: Uuid,
    pub reported_user_name: String,
    pub message_id: Option<Uuid>,
    pub reason: String,
    pub details: String,
    pub status: String,
    pub admin_note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct PushSubscriptionItem {
    pub id: Uuid,
    pub user_id: Uuid,
    pub platform: String,
    pub endpoint_or_token: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
