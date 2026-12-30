use crate::models::chat::ChatMessageDto;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateChatRoomRequest {
    pub property_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct SendChatMessageRequest {
    #[validate(length(max = 2000, message = "Message must be at most 2000 characters"))]
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub message_type: Option<String>,
    #[serde(default)]
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct ChatMessagesQuery {
    pub limit: Option<u32>,
    pub before: Option<DateTime<Utc>>,
    pub q: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateViewingCardRequest {
    #[validate(length(min = 1, max = 20))]
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct BlockUserRequest {
    pub user_id: Uuid,
    #[validate(length(max = 300))]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreateChatReportRequest {
    pub message_id: Option<Uuid>,
    #[validate(length(min = 2, max = 60))]
    pub reason: String,
    #[validate(length(max = 1000))]
    pub details: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct RegisterPushDeviceRequest {
    #[validate(length(min = 2, max = 20))]
    pub platform: String,
    #[validate(length(min = 5, max = 1000))]
    pub endpoint_or_token: String,
    #[validate(length(max = 500))]
    pub p256dh: Option<String>,
    #[validate(length(max = 500))]
    pub auth_secret: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WsTicketResponse {
    pub ticket: String,
    pub expires_in: u64,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct WsQuery {
    pub ticket: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatWsEvent {
    Connected {
        user_id: Uuid,
    },
    Message {
        room_id: Uuid,
        message: ChatMessageDto,
    },
    MessageUpdated {
        room_id: Uuid,
        message: ChatMessageDto,
    },
    Typing {
        room_id: Uuid,
        user_id: Uuid,
        is_typing: bool,
    },
    Read {
        room_id: Uuid,
        reader_id: Uuid,
        read_at: DateTime<Utc>,
    },
    Presence {
        user_id: Uuid,
        online: bool,
    },
    Notification {
        title: String,
        body: String,
        link: Option<String>,
    },
    Pong,
    Error {
        code: String,
        message: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatClientCommand {
    SendMessage {
        room_id: Uuid,
        #[serde(default)]
        body: String,
        #[serde(default)]
        message_type: Option<String>,
        #[serde(default)]
        metadata: Option<Value>,
    },
    Typing {
        room_id: Uuid,
        is_typing: bool,
    },
    MarkRead {
        room_id: Uuid,
    },
    Ping,
}
