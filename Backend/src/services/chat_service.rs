use crate::dto::chat::ChatWsEvent;
use crate::error::{AppError, AppResult};
use crate::models::chat::{
    BlockedUserItem, ChatMessageDto, ChatReportItem, ChatRoomSummary, ChatRoomsListResponse,
};
use crate::services::chat_hub::ChatHub;
use crate::services::notification_service;
use crate::services::property_service::escape_like_pattern;
use crate::utils::upload::is_safe_upload_url;
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
struct RawRoomRow {
    id: Uuid,
    property_id: Uuid,
    property_name: String,
    property_slug: String,
    property_image: Option<String>,
    property_price: i64,
    listing_intent: String,
    buyer_id: Uuid,
    seller_id: Uuid,
    buyer_name: String,
    buyer_avatar: Option<String>,
    seller_name: String,
    seller_avatar: Option<String>,
    is_blocked_by_me: bool,
    is_blocked_by_counterpart: bool,
    last_message_preview: String,
    last_message_at: DateTime<Utc>,
    unread_count: i64,
    created_at: DateTime<Utc>,
}

async fn to_room_summary(hub: &ChatHub, row: RawRoomRow, viewer_id: Uuid) -> ChatRoomSummary {
    let viewer_is_buyer = row.buyer_id == viewer_id;
    let (counterpart_id, counterpart_name, counterpart_avatar, counterpart_role) =
        if viewer_is_buyer {
            (row.seller_id, row.seller_name, row.seller_avatar, "seller")
        } else {
            (row.buyer_id, row.buyer_name, row.buyer_avatar, "buyer")
        };
    let counterpart_online = hub.is_online(counterpart_id).await;

    ChatRoomSummary {
        id: row.id,
        property_id: row.property_id,
        property_name: row.property_name,
        property_slug: row.property_slug,
        property_image: row.property_image,
        property_price: row.property_price,
        listing_intent: row.listing_intent,
        buyer_id: row.buyer_id,
        seller_id: row.seller_id,
        counterpart_id,
        counterpart_name,
        counterpart_avatar,
        counterpart_role: counterpart_role.to_string(),
        counterpart_online,
        is_blocked_by_me: row.is_blocked_by_me,
        is_blocked_by_counterpart: row.is_blocked_by_counterpart,
        last_message_preview: row.last_message_preview,
        last_message_at: row.last_message_at,
        unread_count: row.unread_count,
        created_at: row.created_at,
    }
}

const ROOM_SELECT: &str = r#"
SELECT r.id, r.property_id, p.name AS property_name, p.slug AS property_slug,
       p.first_image AS property_image, p.price AS property_price, p.listing_intent,
       r.buyer_id, r.seller_id,
       b.display_name AS buyer_name, b.photo_url AS buyer_avatar,
       s.display_name AS seller_name, s.photo_url AS seller_avatar,
       EXISTS (
           SELECT 1 FROM user_blocks ub
           WHERE ub.blocker_id = $1
             AND ub.blocked_id = CASE WHEN r.buyer_id = $1 THEN r.seller_id ELSE r.buyer_id END
       ) AS is_blocked_by_me,
       EXISTS (
           SELECT 1 FROM user_blocks ub
           WHERE ub.blocker_id = CASE WHEN r.buyer_id = $1 THEN r.seller_id ELSE r.buyer_id END
             AND ub.blocked_id = $1
       ) AS is_blocked_by_counterpart,
       r.last_message_preview, r.last_message_at,
       COALESCE((
           SELECT COUNT(*) FROM chat_messages m
           WHERE m.room_id = r.id AND m.sender_id != $1 AND m.read_at IS NULL
       ), 0) AS unread_count,
       r.created_at
FROM chat_rooms r
JOIN properties p ON p.id = r.property_id
JOIN users b ON b.id = r.buyer_id
JOIN users s ON s.id = r.seller_id
"#;

pub async fn is_blocked_between(pool: &PgPool, user_a: Uuid, user_b: Uuid) -> AppResult<bool> {
    let blocked: bool = sqlx::query_scalar(
        r#"
        SELECT EXISTS (
            SELECT 1 FROM user_blocks
            WHERE (blocker_id = $1 AND blocked_id = $2)
               OR (blocker_id = $2 AND blocked_id = $1)
        )
        "#,
    )
    .bind(user_a)
    .bind(user_b)
    .fetch_one(pool)
    .await?;
    Ok(blocked)
}

pub async fn open_or_create_room(
    pool: &PgPool,
    hub: &ChatHub,
    property_id: Uuid,
    buyer_id: Uuid,
) -> AppResult<ChatRoomSummary> {
    let prop: Option<(Uuid, bool)> =
        sqlx::query_as("SELECT owner_id, is_public FROM properties WHERE id = $1")
            .bind(property_id)
            .fetch_optional(pool)
            .await?;

    let (seller_id, is_public) =
        prop.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if !is_public {
        return Err(AppError::NotFound("Property not found".to_string()));
    }
    if seller_id == buyer_id {
        return Err(AppError::BadRequest(
            "Cannot start a chat on your own listing".to_string(),
        ));
    }

    let (room_id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO chat_rooms (property_id, buyer_id, seller_id)
        VALUES ($1, $2, $3)
        ON CONFLICT (property_id, buyer_id) DO UPDATE SET updated_at = NOW()
        RETURNING id
        "#,
    )
    .bind(property_id)
    .bind(buyer_id)
    .bind(seller_id)
    .fetch_one(pool)
    .await?;

    let sql = format!("{ROOM_SELECT} WHERE r.id = $2");
    let row: RawRoomRow = sqlx::query_as(&sql)
        .bind(buyer_id)
        .bind(room_id)
        .fetch_one(pool)
        .await?;

    Ok(to_room_summary(hub, row, buyer_id).await)
}

pub async fn list_rooms(
    pool: &PgPool,
    hub: &ChatHub,
    user_id: Uuid,
) -> AppResult<ChatRoomsListResponse> {
    let sql = format!(
        "{ROOM_SELECT} WHERE r.buyer_id = $1 OR r.seller_id = $1 ORDER BY r.last_message_at DESC LIMIT 100"
    );
    let rows: Vec<RawRoomRow> = sqlx::query_as(&sql).bind(user_id).fetch_all(pool).await?;

    let mut total_unread = 0i64;
    let mut rooms = Vec::with_capacity(rows.len());
    for row in rows {
        total_unread += row.unread_count;
        rooms.push(to_room_summary(hub, row, user_id).await);
    }

    Ok(ChatRoomsListResponse {
        rooms,
        total_unread,
    })
}

pub async fn get_room_participants(
    pool: &PgPool,
    room_id: Uuid,
    user_id: Uuid,
) -> AppResult<(Uuid, Uuid)> {
    let row: Option<(Uuid, Uuid)> =
        sqlx::query_as("SELECT buyer_id, seller_id FROM chat_rooms WHERE id = $1")
            .bind(room_id)
            .fetch_optional(pool)
            .await?;
    let (buyer_id, seller_id) =
        row.ok_or_else(|| AppError::NotFound("Chat room not found".to_string()))?;

    if user_id != buyer_id && user_id != seller_id {
        return Err(AppError::Forbidden(
            "You do not have access to this chat room".to_string(),
        ));
    }
    Ok((buyer_id, seller_id))
}

pub async fn list_messages(
    pool: &PgPool,
    room_id: Uuid,
    user_id: Uuid,
    limit: Option<u32>,
    before: Option<DateTime<Utc>>,
    search_q: Option<&str>,
) -> AppResult<Vec<ChatMessageDto>> {
    get_room_participants(pool, room_id, user_id).await?;
    let lim = limit.unwrap_or(50).clamp(1, 100) as i64;
    let q_clean = search_q.map(str::trim).filter(|s| !s.is_empty());

    let mut rows: Vec<ChatMessageDto> = match (before, q_clean) {
        (Some(ts), Some(q)) => {
            let pattern = escape_like_pattern(q);
            sqlx::query_as(
                r#"
                SELECT m.id, m.room_id, m.sender_id, u.display_name AS sender_name,
                       m.message_type, m.body, m.metadata, m.read_at, m.created_at
                FROM chat_messages m
                JOIN users u ON u.id = m.sender_id
                WHERE m.room_id = $1 AND m.created_at < $2 AND m.body ILIKE $3 ESCAPE '\'
                ORDER BY m.created_at DESC
                LIMIT $4
                "#,
            )
            .bind(room_id)
            .bind(ts)
            .bind(pattern)
            .bind(lim)
            .fetch_all(pool)
            .await?
        }
        (None, Some(q)) => {
            let pattern = escape_like_pattern(q);
            sqlx::query_as(
                r#"
                SELECT m.id, m.room_id, m.sender_id, u.display_name AS sender_name,
                       m.message_type, m.body, m.metadata, m.read_at, m.created_at
                FROM chat_messages m
                JOIN users u ON u.id = m.sender_id
                WHERE m.room_id = $1 AND m.body ILIKE $2 ESCAPE '\'
                ORDER BY m.created_at DESC
                LIMIT $3
                "#,
            )
            .bind(room_id)
            .bind(pattern)
            .bind(lim)
            .fetch_all(pool)
            .await?
        }
        (Some(ts), None) => {
            sqlx::query_as(
                r#"
                SELECT m.id, m.room_id, m.sender_id, u.display_name AS sender_name,
                       m.message_type, m.body, m.metadata, m.read_at, m.created_at
                FROM chat_messages m
                JOIN users u ON u.id = m.sender_id
                WHERE m.room_id = $1 AND m.created_at < $2
                ORDER BY m.created_at DESC
                LIMIT $3
                "#,
            )
            .bind(room_id)
            .bind(ts)
            .bind(lim)
            .fetch_all(pool)
            .await?
        }
        (None, None) => {
            sqlx::query_as(
                r#"
                SELECT m.id, m.room_id, m.sender_id, u.display_name AS sender_name,
                       m.message_type, m.body, m.metadata, m.read_at, m.created_at
                FROM chat_messages m
                JOIN users u ON u.id = m.sender_id
                WHERE m.room_id = $1
                ORDER BY m.created_at DESC
                LIMIT $2
                "#,
            )
            .bind(room_id)
            .bind(lim)
            .fetch_all(pool)
            .await?
        }
    };

    rows.reverse();
    Ok(rows)
}

fn validate_rich_message(
    raw_type: Option<&str>,
    raw_body: &str,
    raw_meta: Option<&Value>,
) -> AppResult<(&'static str, String, Value, String)> {
    let msg_type = match raw_type
        .map(|s| s.trim().to_ascii_lowercase())
        .as_deref()
        .unwrap_or("text")
    {
        "text" | "" => "text",
        "image" => "image",
        "location" => "location",
        "viewing_card" => "viewing_card",
        _ => {
            return Err(AppError::Validation(
                "Unsupported message_type (allowed: text, image, location, viewing_card)"
                    .to_string(),
                None,
            ))
        }
    };

    let body = raw_body.trim().to_string();
    if body.chars().count() > 2000 {
        return Err(AppError::Validation(
            "Message must be at most 2000 characters".to_string(),
            None,
        ));
    }

    if msg_type == "text" {
        if body.is_empty() {
            return Err(AppError::Validation(
                "Message must be 1-2000 characters".to_string(),
                None,
            ));
        }
        let preview: String = body.chars().take(120).collect();
        return Ok(("text", body, json!({}), preview));
    }

    let meta = raw_meta.cloned().unwrap_or_else(|| json!({}));
    if !meta.is_object() {
        return Err(AppError::Validation(
            "metadata must be a JSON object".to_string(),
            None,
        ));
    }
    if serde_json::to_vec(&meta).map(|v| v.len()).unwrap_or(9999) > 2048 {
        return Err(AppError::Validation(
            "metadata must not exceed 2048 bytes".to_string(),
            None,
        ));
    }

    match msg_type {
        "image" => {
            let image_url = meta
                .get("image_url")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            if !is_safe_upload_url(image_url) {
                return Err(AppError::Validation(
                    "Invalid image_url for chat image message".to_string(),
                    None,
                ));
            }
            let thumb = meta
                .get("thumbnail_url")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if let Some(t) = thumb {
                if !is_safe_upload_url(t) {
                    return Err(AppError::Validation(
                        "Invalid thumbnail_url for chat image message".to_string(),
                        None,
                    ));
                }
            }
            let sanitized = json!({
                "image_url": image_url,
                "thumbnail_url": thumb.unwrap_or(image_url),
            });
            let preview = if body.is_empty() {
                "[รูปภาพ]".to_string()
            } else {
                format!("[รูปภาพ] {}", body.chars().take(100).collect::<String>())
            };
            Ok(("image", body, sanitized, preview))
        }
        "location" => {
            let lat = meta
                .get("latitude")
                .and_then(|v| v.as_f64())
                .ok_or_else(|| {
                    AppError::Validation("latitude is required for location message".to_string(), None)
                })?;
            let lng = meta
                .get("longitude")
                .and_then(|v| v.as_f64())
                .ok_or_else(|| {
                    AppError::Validation("longitude is required for location message".to_string(), None)
                })?;
            if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
                return Err(AppError::Validation("latitude out of range".to_string(), None));
            }
            if !lng.is_finite() || !(-180.0..=180.0).contains(&lng) {
                return Err(AppError::Validation("longitude out of range".to_string(), None));
            }
            let label: String = meta
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .chars()
                .take(160)
                .collect();
            let sanitized = json!({
                "latitude": lat,
                "longitude": lng,
                "label": label,
            });
            let preview = if !label.is_empty() {
                format!("[พิกัดแผนที่] {label}")
            } else {
                "[พิกัดแผนที่]".to_string()
            };
            Ok(("location", body, sanitized, preview))
        }
        "viewing_card" => {
            let date_str = meta
                .get("viewing_date")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            if NaiveDate::parse_from_str(date_str, "%Y-%m-%d").is_err() {
                return Err(AppError::Validation(
                    "viewing_date must be YYYY-MM-DD".to_string(),
                    None,
                ));
            }
            let time_str: String = meta
                .get("viewing_time")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .chars()
                .take(40)
                .collect();
            if time_str.is_empty() {
                return Err(AppError::Validation(
                    "viewing_time is required".to_string(),
                    None,
                ));
            }
            let note: String = meta
                .get("note")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .chars()
                .take(300)
                .collect();
            let sanitized = json!({
                "viewing_date": date_str,
                "viewing_time": time_str,
                "note": note,
                "status": "pending",
            });
            let preview = format!("[นัดเข้าชมบ้าน {date_str}] {time_str}");
            let body_final = if body.is_empty() {
                preview.clone()
            } else {
                body
            };
            Ok(("viewing_card", body_final, sanitized, preview))
        }
        _ => unreachable!(),
    }
}

pub async fn send_message(
    pool: &PgPool,
    hub: &ChatHub,
    room_id: Uuid,
    sender_id: Uuid,
    raw_body: &str,
) -> AppResult<ChatMessageDto> {
    send_rich_message(pool, hub, room_id, sender_id, raw_body, None, None).await
}

pub async fn send_rich_message(
    pool: &PgPool,
    hub: &ChatHub,
    room_id: Uuid,
    sender_id: Uuid,
    raw_body: &str,
    raw_type: Option<&str>,
    raw_meta: Option<&Value>,
) -> AppResult<ChatMessageDto> {
    let (msg_type, body, metadata, preview) = validate_rich_message(raw_type, raw_body, raw_meta)?;

    // An open socket outlives the session that started it
    crate::services::auth_service::ensure_not_suspended(pool, sender_id).await?;
    let (buyer_id, seller_id) = get_room_participants(pool, room_id, sender_id).await?;
    let counterpart_id = if sender_id == buyer_id {
        seller_id
    } else {
        buyer_id
    };

    if is_blocked_between(pool, sender_id, counterpart_id).await? {
        return Err(AppError::Forbidden(
            "Messaging is blocked between these accounts".to_string(),
        ));
    }

    let mut tx = pool.begin().await?;
    let inserted: (Uuid, DateTime<Utc>) = sqlx::query_as(
        r#"
        INSERT INTO chat_messages (room_id, sender_id, message_type, body, metadata)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, created_at
        "#,
    )
    .bind(room_id)
    .bind(sender_id)
    .bind(msg_type)
    .bind(&body)
    .bind(&metadata)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE chat_rooms SET last_message_preview = $1, last_message_at = $2 WHERE id = $3",
    )
    .bind(&preview)
    .bind(inserted.1)
    .bind(room_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    let sender_name: String = sqlx::query_scalar("SELECT display_name FROM users WHERE id = $1")
        .bind(sender_id)
        .fetch_optional(pool)
        .await?
        .unwrap_or_else(|| "User".to_string());

    let dto = ChatMessageDto {
        id: inserted.0,
        room_id,
        sender_id,
        sender_name: sender_name.clone(),
        message_type: msg_type.to_string(),
        body,
        metadata,
        read_at: None,
        created_at: inserted.1,
    };

    hub.broadcast_to_users(
        &[buyer_id, seller_id],
        &ChatWsEvent::Message {
            room_id,
            message: dto.clone(),
        },
    )
    .await;

    let link = format!("/chat?room={room_id}");
    let notif_title = format!("New message from {sender_name}");
    if !hub.is_online(counterpart_id).await {
        let _ = notification_service::create_notification(
            pool,
            counterpart_id,
            "chat_message",
            &notif_title,
            &preview,
            Some(&link),
        )
        .await;
    } else {
        hub.send_to_user(
            counterpart_id,
            &ChatWsEvent::Notification {
                title: notif_title,
                body: preview,
                link: Some(link),
            },
        )
        .await;
    }

    Ok(dto)
}

pub async fn update_viewing_card_status(
    pool: &PgPool,
    hub: &ChatHub,
    room_id: Uuid,
    msg_id: Uuid,
    actor_id: Uuid,
    raw_status: &str,
) -> AppResult<ChatMessageDto> {
    let status = raw_status.trim().to_ascii_lowercase();
    if status != "confirmed" && status != "declined" {
        return Err(AppError::Validation(
            "status must be 'confirmed' or 'declined'".to_string(),
            None,
        ));
    }
    let (buyer_id, seller_id) = get_room_participants(pool, room_id, actor_id).await?;
    let existing: Option<(Uuid, String, Value)> = sqlx::query_as(
        "SELECT sender_id, message_type, metadata FROM chat_messages WHERE id = $1 AND room_id = $2",
    )
    .bind(msg_id)
    .bind(room_id)
    .fetch_optional(pool)
    .await?;

    let (sender_id, message_type, mut meta) =
        existing.ok_or_else(|| AppError::NotFound("Message not found".to_string()))?;
    if message_type != "viewing_card" {
        return Err(AppError::BadRequest(
            "Message is not a viewing appointment card".to_string(),
        ));
    }
    if status == "confirmed" && sender_id == actor_id {
        return Err(AppError::Forbidden(
            "Only the recipient can confirm a viewing appointment".to_string(),
        ));
    }

    if let Some(obj) = meta.as_object_mut() {
        obj.insert("status".to_string(), json!(status));
        obj.insert("responded_by".to_string(), json!(actor_id.to_string()));
        obj.insert("responded_at".to_string(), json!(Utc::now().to_rfc3339()));
    }

    let updated: ChatMessageDto = sqlx::query_as(
        r#"
        UPDATE chat_messages m
        SET metadata = $1
        FROM users u
        WHERE m.id = $2 AND m.room_id = $3 AND u.id = m.sender_id
        RETURNING m.id, m.room_id, m.sender_id, u.display_name AS sender_name,
                  m.message_type, m.body, m.metadata, m.read_at, m.created_at
        "#,
    )
    .bind(&meta)
    .bind(msg_id)
    .bind(room_id)
    .fetch_one(pool)
    .await?;

    hub.broadcast_to_users(
        &[buyer_id, seller_id],
        &ChatWsEvent::MessageUpdated {
            room_id,
            message: updated.clone(),
        },
    )
    .await;

    let counterpart_id = if actor_id == buyer_id {
        seller_id
    } else {
        buyer_id
    };
    let status_label = if status == "confirmed" {
        "confirmed"
    } else {
        "declined"
    };
    let link = format!("/chat?room={room_id}");
    let _ = notification_service::create_notification(
        pool,
        counterpart_id,
        "viewing_update",
        &format!("Viewing appointment {status_label}"),
        &updated.body,
        Some(&link),
    )
    .await;

    Ok(updated)
}

pub async fn block_user(
    pool: &PgPool,
    blocker_id: Uuid,
    blocked_id: Uuid,
    reason: Option<&str>,
) -> AppResult<()> {
    if blocker_id == blocked_id {
        return Err(AppError::BadRequest("You cannot block yourself".to_string()));
    }
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE id = $1")
        .bind(blocked_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("User not found".to_string()));
    }
    let clean_reason = reason.unwrap_or("").trim();
    sqlx::query(
        r#"
        INSERT INTO user_blocks (blocker_id, blocked_id, reason)
        VALUES ($1, $2, $3)
        ON CONFLICT (blocker_id, blocked_id) DO UPDATE SET reason = EXCLUDED.reason
        "#,
    )
    .bind(blocker_id)
    .bind(blocked_id)
    .bind(clean_reason)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn unblock_user(pool: &PgPool, blocker_id: Uuid, blocked_id: Uuid) -> AppResult<()> {
    sqlx::query("DELETE FROM user_blocks WHERE blocker_id = $1 AND blocked_id = $2")
        .bind(blocker_id)
        .bind(blocked_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_blocked_users(pool: &PgPool, blocker_id: Uuid) -> AppResult<Vec<BlockedUserItem>> {
    let items: Vec<BlockedUserItem> = sqlx::query_as(
        r#"
        SELECT ub.blocked_id, u.display_name, u.photo_url, ub.reason, ub.created_at
        FROM user_blocks ub
        JOIN users u ON u.id = ub.blocked_id
        WHERE ub.blocker_id = $1
        ORDER BY ub.created_at DESC
        "#,
    )
    .bind(blocker_id)
    .fetch_all(pool)
    .await?;
    Ok(items)
}

pub async fn report_chat_room(
    pool: &PgPool,
    room_id: Uuid,
    reporter_id: Uuid,
    message_id: Option<Uuid>,
    reason: &str,
    details: Option<&str>,
) -> AppResult<ChatReportItem> {
    let (buyer_id, seller_id) = get_room_participants(pool, room_id, reporter_id).await?;
    let reported_user_id = if reporter_id == buyer_id {
        seller_id
    } else {
        buyer_id
    };

    if let Some(mid) = message_id {
        let ok: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM chat_messages WHERE id = $1 AND room_id = $2")
                .bind(mid)
                .bind(room_id)
                .fetch_optional(pool)
                .await?;
        if ok.is_none() {
            return Err(AppError::NotFound("Message not found in this room".to_string()));
        }
    }

    let (report_id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO chat_reports (room_id, reporter_id, reported_user_id, message_id, reason, details)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id
        "#,
    )
    .bind(room_id)
    .bind(reporter_id)
    .bind(reported_user_id)
    .bind(message_id)
    .bind(reason.trim())
    .bind(details.unwrap_or("").trim())
    .fetch_one(pool)
    .await?;

    let item: ChatReportItem = sqlx::query_as(
        r#"
        SELECT cr.id, cr.room_id, cr.reporter_id, r.display_name AS reporter_name,
               cr.reported_user_id, t.display_name AS reported_user_name,
               cr.message_id, cr.reason, cr.details, cr.status, cr.admin_note,
               cr.created_at, cr.updated_at
        FROM chat_reports cr
        JOIN users r ON r.id = cr.reporter_id
        JOIN users t ON t.id = cr.reported_user_id
        WHERE cr.id = $1
        "#,
    )
    .bind(report_id)
    .fetch_one(pool)
    .await?;
    Ok(item)
}

pub async fn list_chat_reports_admin(pool: &PgPool) -> AppResult<Vec<ChatReportItem>> {
    let items: Vec<ChatReportItem> = sqlx::query_as(
        r#"
        SELECT cr.id, cr.room_id, cr.reporter_id, r.display_name AS reporter_name,
               cr.reported_user_id, t.display_name AS reported_user_name,
               cr.message_id, cr.reason, cr.details, cr.status, cr.admin_note,
               cr.created_at, cr.updated_at
        FROM chat_reports cr
        JOIN users r ON r.id = cr.reporter_id
        JOIN users t ON t.id = cr.reported_user_id
        ORDER BY cr.created_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(pool)
    .await?;
    Ok(items)
}

pub async fn update_chat_report_admin(
    pool: &PgPool,
    report_id: Uuid,
    status: &str,
    admin_note: Option<&str>,
) -> AppResult<ChatReportItem> {
    let st = status.trim().to_ascii_lowercase();
    if !matches!(st.as_str(), "open" | "reviewed" | "resolved" | "dismissed") {
        return Err(AppError::Validation("Invalid report status".to_string(), None));
    }
    let updated: Option<(Uuid,)> = sqlx::query_as(
        "UPDATE chat_reports SET status = $1, admin_note = $2 WHERE id = $3 RETURNING id",
    )
    .bind(&st)
    .bind(admin_note.map(str::trim).filter(|s| !s.is_empty()))
    .bind(report_id)
    .fetch_optional(pool)
    .await?;
    if updated.is_none() {
        return Err(AppError::NotFound("Chat report not found".to_string()));
    }
    let item: ChatReportItem = sqlx::query_as(
        r#"
        SELECT cr.id, cr.room_id, cr.reporter_id, r.display_name AS reporter_name,
               cr.reported_user_id, t.display_name AS reported_user_name,
               cr.message_id, cr.reason, cr.details, cr.status, cr.admin_note,
               cr.created_at, cr.updated_at
        FROM chat_reports cr
        JOIN users r ON r.id = cr.reporter_id
        JOIN users t ON t.id = cr.reported_user_id
        WHERE cr.id = $1
        "#,
    )
    .bind(report_id)
    .fetch_one(pool)
    .await?;
    Ok(item)
}

pub async fn mark_room_read(
    pool: &PgPool,
    hub: &ChatHub,
    room_id: Uuid,
    reader_id: Uuid,
) -> AppResult<i64> {
    let (buyer_id, seller_id) = get_room_participants(pool, room_id, reader_id).await?;
    let now = Utc::now();
    let res = sqlx::query(
        "UPDATE chat_messages SET read_at = $1 WHERE room_id = $2 AND sender_id != $3 AND read_at IS NULL",
    )
    .bind(now)
    .bind(room_id)
    .bind(reader_id)
    .execute(pool)
    .await?;

    let affected = res.rows_affected() as i64;
    if affected > 0 {
        hub.broadcast_to_users(
            &[buyer_id, seller_id],
            &ChatWsEvent::Read {
                room_id,
                reader_id,
                read_at: now,
            },
        )
        .await;
    }
    Ok(affected)
}

pub async fn list_counterpart_ids(pool: &PgPool, user_id: Uuid) -> Vec<Uuid> {
    let rows: Result<Vec<(Uuid,)>, _> = sqlx::query_as(
        r#"
        SELECT DISTINCT CASE WHEN buyer_id = $1 THEN seller_id ELSE buyer_id END AS other_id
        FROM chat_rooms
        WHERE buyer_id = $1 OR seller_id = $1
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await;
    rows.unwrap_or_default()
        .into_iter()
        .map(|(id,)| id)
        .collect()
}
