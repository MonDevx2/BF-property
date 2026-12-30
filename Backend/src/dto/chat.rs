use crate::models::chat::ChatMessageDto;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateChatRoomRequest {
    pub property_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct SendChatMessageRequest {
    #[validate(length(min = 1, max = 2000, message = "Message must be 1-2000 characters"))]
    pub body: String,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct ChatMessagesQuery {
    pub limit: Option<u32>,
    pub before: Option<DateTime<Utc>>,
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
    Pong,
    Error {
        code: String,
        message: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatClientCommand {
    SendMessage { room_id: Uuid, body: String },
    Typing { room_id: Uuid, is_typing: bool },
    MarkRead { room_id: Uuid },
    Ping,
}
