use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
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
    pub body: String,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChatRoomsListResponse {
    pub rooms: Vec<ChatRoomSummary>,
    pub total_unread: i64,
}
