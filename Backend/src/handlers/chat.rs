use crate::dto::chat::{
    BlockUserRequest, ChatClientCommand, ChatMessagesQuery, ChatWsEvent, CreateChatReportRequest,
    CreateChatRoomRequest, SendChatMessageRequest, UpdateViewingCardRequest, WsQuery,
    WsTicketResponse,
};
use crate::dto::common::{ApiResponse, MessageResponse};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::chat::{
    BlockedUserItem, ChatMessageDto, ChatReportItem, ChatRoomSummary, ChatRoomsListResponse,
};
use crate::services::chat_service;
use crate::AppState;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::{SinkExt, StreamExt};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use uuid::Uuid;
use validator::Validate;

const WS_RATE_WINDOW: Duration = Duration::from_secs(10);
const WS_RATE_MAX_COMMANDS: usize = 20;
const WS_PING_EVERY: Duration = Duration::from_secs(30);
const WS_SILENCE_LIMIT: Duration = Duration::from_secs(75);

#[utoipa::path(
    post,
    path = "/api/v1/chat/rooms",
    tag = "Chat",
    security(("bearer_auth" = [])),
    request_body = CreateChatRoomRequest,
    responses(
        (status = 200, description = "Chat room opened or created", body = ApiResponse<ChatRoomSummary>),
        (status = 400, description = "Cannot chat on own listing"),
        (status = 404, description = "Property not found")
    )
)]
pub async fn create_room(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateChatRoomRequest>,
) -> AppResult<Json<ApiResponse<ChatRoomSummary>>> {
    let room =
        chat_service::open_or_create_room(&state.pool, &state.chat_hub, req.property_id, user.id)
            .await?;
    Ok(Json(ApiResponse::new(room)))
}

#[utoipa::path(
    get,
    path = "/api/v1/chat/rooms",
    tag = "Chat",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "User's chat rooms", body = ApiResponse<ChatRoomsListResponse>))
)]
pub async fn list_rooms(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<ChatRoomsListResponse>>> {
    let data = chat_service::list_rooms(&state.pool, &state.chat_hub, user.id).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/chat/rooms/{id}/messages",
    tag = "Chat",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Chat room UUID"), ChatMessagesQuery),
    responses(
        (status = 200, description = "Room messages (supports optional ?q= search)", body = ApiResponse<Vec<ChatMessageDto>>),
        (status = 403, description = "Not a room participant")
    )
)]
pub async fn list_messages(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<ChatMessagesQuery>,
) -> AppResult<Json<ApiResponse<Vec<ChatMessageDto>>>> {
    let items = chat_service::list_messages(
        &state.pool,
        id,
        user.id,
        query.limit,
        query.before,
        query.q.as_deref(),
    )
    .await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/chat/rooms/{id}/messages",
    tag = "Chat",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Chat room UUID")),
    request_body = SendChatMessageRequest,
    responses(
        (status = 201, description = "Message sent and broadcast", body = ApiResponse<ChatMessageDto>),
        (status = 403, description = "Not a room participant or blocked")
    )
)]
pub async fn send_message(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SendChatMessageRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<ChatMessageDto>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let msg = chat_service::send_rich_message(
        &state.pool,
        &state.chat_hub,
        id,
        user.id,
        &req.body,
        req.message_type.as_deref(),
        req.metadata.as_ref(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(msg))))
}

#[utoipa::path(
    patch,
    path = "/api/v1/chat/rooms/{id}/messages/{msg_id}/viewing",
    tag = "Chat",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Chat room UUID"),
        ("msg_id" = Uuid, Path, description = "Viewing card message UUID")
    ),
    request_body = UpdateViewingCardRequest,
    responses((status = 200, description = "Viewing card updated", body = ApiResponse<ChatMessageDto>))
)]
pub async fn update_viewing_card(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, msg_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateViewingCardRequest>,
) -> AppResult<Json<ApiResponse<ChatMessageDto>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let msg = chat_service::update_viewing_card_status(
        &state.pool,
        &state.chat_hub,
        id,
        msg_id,
        user.id,
        &req.status,
    )
    .await?;
    Ok(Json(ApiResponse::new(msg)))
}

#[utoipa::path(
    post,
    path = "/api/v1/chat/rooms/{id}/read",
    tag = "Chat",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Chat room UUID")),
    responses((status = 200, description = "Messages marked as read"))
)]
pub async fn mark_read(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    let updated = chat_service::mark_room_read(&state.pool, &state.chat_hub, id, user.id).await?;
    Ok(Json(ApiResponse::new(
        serde_json::json!({ "updated": updated }),
    )))
}

#[utoipa::path(
    get,
    path = "/api/v1/chat/blocks",
    tag = "Chat",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Users blocked by current user", body = ApiResponse<Vec<BlockedUserItem>>))
)]
pub async fn list_blocks(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<BlockedUserItem>>>> {
    let items = chat_service::list_blocked_users(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/chat/blocks",
    tag = "Chat",
    security(("bearer_auth" = [])),
    request_body = BlockUserRequest,
    responses((status = 200, description = "User blocked", body = ApiResponse<MessageResponse>))
)]
pub async fn block_user(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<BlockUserRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    chat_service::block_user(&state.pool, user.id, req.user_id, req.reason.as_deref()).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "User blocked".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    delete,
    path = "/api/v1/chat/blocks/{user_id}",
    tag = "Chat",
    security(("bearer_auth" = [])),
    params(("user_id" = Uuid, Path, description = "Blocked user UUID")),
    responses((status = 200, description = "User unblocked", body = ApiResponse<MessageResponse>))
)]
pub async fn unblock_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(target_id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    chat_service::unblock_user(&state.pool, user.id, target_id).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "User unblocked".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/chat/rooms/{id}/report",
    tag = "Chat",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Chat room UUID")),
    request_body = CreateChatReportRequest,
    responses((status = 201, description = "Chat report submitted", body = ApiResponse<ChatReportItem>))
)]
pub async fn report_room(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateChatReportRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<ChatReportItem>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = chat_service::report_chat_room(
        &state.pool,
        id,
        user.id,
        req.message_id,
        &req.reason,
        req.details.as_deref(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(item))))
}

#[utoipa::path(
    post,
    path = "/api/v1/chat/ws-ticket",
    tag = "Chat",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Single-use WebSocket ticket (30s TTL)", body = ApiResponse<WsTicketResponse>))
)]
pub async fn issue_ws_ticket(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<WsTicketResponse>>> {
    let (ticket, expires_in) = state.chat_hub.issue_ticket(user.id);
    Ok(Json(ApiResponse::new(WsTicketResponse {
        ticket,
        expires_in,
    })))
}

fn is_origin_allowed(origin: &str, allowed: &[String]) -> bool {
    let norm = origin.trim().trim_end_matches('/');
    allowed
        .iter()
        .any(|o| o.trim() != "*" && o.trim().trim_end_matches('/').eq_ignore_ascii_case(norm))
}

pub async fn ws_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<WsQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    // CSWSH protection: validate Origin header against allowlisted origins when present.
    if let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
        if !is_origin_allowed(origin, &state.config.cors_origins) {
            return AppError::Forbidden("WebSocket origin is not allowed".to_string())
                .into_response();
        }
    }

    let Some(ticket) = query.ticket.as_deref() else {
        return AppError::Unauthorized("WebSocket ticket required".to_string()).into_response();
    };
    let Some(user_id) = state.chat_hub.consume_ticket(ticket) else {
        return AppError::Unauthorized("Invalid or expired WebSocket ticket".to_string())
            .into_response();
    };

    // Confirm user still exists in PostgreSQL.
    let exists: Result<Option<(Uuid,)>, _> = sqlx::query_as(
        "SELECT id FROM users WHERE id = $1 AND (suspended_until IS NULL OR suspended_until <= NOW())",
    )
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await;
    if !matches!(exists, Ok(Some(_))) {
        return AppError::Unauthorized("Account no longer exists".to_string()).into_response();
    }

    ws.max_message_size(8192)
        .max_frame_size(8192)
        .on_upgrade(move |socket| handle_ws_socket(socket, state, user_id))
}

async fn handle_ws_socket(socket: WebSocket, state: AppState, user_id: Uuid) {
    let (mut sender, mut receiver) = socket.split();
    let (conn_id, mut rx, became_online) = state.chat_hub.register(user_id).await;

    state
        .chat_hub
        .send_to_user(user_id, &ChatWsEvent::Connected { user_id })
        .await;

    if became_online {
        let counterparts = chat_service::list_counterpart_ids(&state.pool, user_id).await;
        if !counterparts.is_empty() {
            state
                .chat_hub
                .broadcast_to_users(
                    &counterparts,
                    &ChatWsEvent::Presence {
                        user_id,
                        online: true,
                    },
                )
                .await;
        }
    }

    let mut cmd_times: VecDeque<Instant> = VecDeque::new();
    let mut heartbeat = tokio::time::interval(WS_PING_EVERY);
    let mut last_heard = Instant::now();

    loop {
        tokio::select! {
            // A phone that lost its signal does not say goodbye. Without this, its owner would look
            // online for a long time and get no push alert.
            _ = heartbeat.tick() => {
                if last_heard.elapsed() > WS_SILENCE_LIMIT
                    || sender.send(Message::Ping(Vec::new().into())).await.is_err()
                {
                    break;
                }
            }
            maybe_out = rx.recv() => {
                let Some(text) = maybe_out else { break; };
                if sender.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
            maybe_in = receiver.next() => {
                let Some(Ok(msg)) = maybe_in else { break; };
                last_heard = Instant::now();
                match msg {
                    Message::Text(raw) => {
                        let now = Instant::now();
                        while let Some(&front) = cmd_times.front() {
                            if now.duration_since(front) >= WS_RATE_WINDOW {
                                cmd_times.pop_front();
                            } else {
                                break;
                            }
                        }
                        if cmd_times.len() >= WS_RATE_MAX_COMMANDS {
                            state.chat_hub.send_to_user(
                                user_id,
                                &ChatWsEvent::Error {
                                    code: "RATE_LIMITED".to_string(),
                                    message: "Too many messages; please slow down".to_string(),
                                },
                            ).await;
                            continue;
                        }
                        cmd_times.push_back(now);

                        match serde_json::from_str::<ChatClientCommand>(&raw) {
                            Ok(ChatClientCommand::Ping) => {
                                state.chat_hub.send_to_user(user_id, &ChatWsEvent::Pong).await;
                            }
                            Ok(ChatClientCommand::SendMessage {
                                room_id,
                                body,
                                message_type,
                                metadata,
                            }) => {
                                if let Err(err) = chat_service::send_rich_message(
                                    &state.pool,
                                    &state.chat_hub,
                                    room_id,
                                    user_id,
                                    &body,
                                    message_type.as_deref(),
                                    metadata.as_ref(),
                                ).await {
                                    let (_, code) = err.status_and_code();
                                    state.chat_hub.send_to_user(
                                        user_id,
                                        &ChatWsEvent::Error {
                                            code: code.to_string(),
                                            message: err.to_string(),
                                        },
                                    ).await;
                                }
                            }
                            Ok(ChatClientCommand::Typing { room_id, is_typing }) => {
                                if let Ok((buyer_id, seller_id)) = chat_service::get_room_participants(
                                    &state.pool,
                                    room_id,
                                    user_id,
                                ).await {
                                    let counterpart = if user_id == buyer_id { seller_id } else { buyer_id };
                                    if !matches!(chat_service::is_blocked_between(&state.pool, user_id, counterpart).await, Ok(true)) {
                                        state.chat_hub.send_to_user(
                                            counterpart,
                                            &ChatWsEvent::Typing {
                                                room_id,
                                                user_id,
                                                is_typing,
                                            },
                                        ).await;
                                    }
                                }
                            }
                            Ok(ChatClientCommand::MarkRead { room_id }) => {
                                let _ = chat_service::mark_room_read(
                                    &state.pool,
                                    &state.chat_hub,
                                    room_id,
                                    user_id,
                                ).await;
                            }
                            Err(_) => {
                                state.chat_hub.send_to_user(
                                    user_id,
                                    &ChatWsEvent::Error {
                                        code: "INVALID_COMMAND".to_string(),
                                        message: "Malformed chat command".to_string(),
                                    },
                                ).await;
                            }
                        }
                    }
                    Message::Ping(p) => {
                        if sender.send(Message::Pong(p)).await.is_err() {
                            break;
                        }
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
        }
    }

    let went_offline = state.chat_hub.unregister(user_id, conn_id).await;
    if went_offline {
        let counterparts = chat_service::list_counterpart_ids(&state.pool, user_id).await;
        if !counterparts.is_empty() {
            state
                .chat_hub
                .broadcast_to_users(
                    &counterparts,
                    &ChatWsEvent::Presence {
                        user_id,
                        online: false,
                    },
                )
                .await;
        }
    }
}
