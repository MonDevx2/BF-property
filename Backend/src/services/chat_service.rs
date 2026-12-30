use crate::dto::chat::ChatWsEvent;
use crate::error::{AppError, AppResult};
use crate::models::chat::{ChatMessageDto, ChatRoomSummary, ChatRoomsListResponse};
use crate::services::chat_hub::ChatHub;
use crate::services::notification_service;
use chrono::{DateTime, Utc};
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

pub async fn open_or_create_room(
    pool: &PgPool,
    hub: &ChatHub,
    property_id: Uuid,
    buyer_id: Uuid,
) -> AppResult<ChatRoomSummary> {
    let prop: Option<(Uuid, i16)> =
        sqlx::query_as("SELECT owner_id, status FROM properties WHERE id = $1")
            .bind(property_id)
            .fetch_optional(pool)
            .await?;

    let (seller_id, status) =
        prop.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if status == 4 {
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
) -> AppResult<Vec<ChatMessageDto>> {
    get_room_participants(pool, room_id, user_id).await?;
    let lim = limit.unwrap_or(50).clamp(1, 100) as i64;

    let mut rows: Vec<ChatMessageDto> = if let Some(ts) = before {
        sqlx::query_as(
            r#"
            SELECT m.id, m.room_id, m.sender_id, u.display_name AS sender_name,
                   m.body, m.read_at, m.created_at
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
    } else {
        sqlx::query_as(
            r#"
            SELECT m.id, m.room_id, m.sender_id, u.display_name AS sender_name,
                   m.body, m.read_at, m.created_at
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
    };

    rows.reverse();
    Ok(rows)
}

pub async fn send_message(
    pool: &PgPool,
    hub: &ChatHub,
    room_id: Uuid,
    sender_id: Uuid,
    raw_body: &str,
) -> AppResult<ChatMessageDto> {
    let body = raw_body.trim();
    let char_len = body.chars().count();
    if char_len == 0 || char_len > 2000 {
        return Err(AppError::Validation(
            "Message must be 1-2000 characters".to_string(),
            None,
        ));
    }

    let (buyer_id, seller_id) = get_room_participants(pool, room_id, sender_id).await?;
    let counterpart_id = if sender_id == buyer_id {
        seller_id
    } else {
        buyer_id
    };
    let preview: String = body.chars().take(120).collect();

    let mut tx = pool.begin().await?;
    let inserted: (Uuid, DateTime<Utc>) = sqlx::query_as(
        r#"
        INSERT INTO chat_messages (room_id, sender_id, body)
        VALUES ($1, $2, $3)
        RETURNING id, created_at
        "#,
    )
    .bind(room_id)
    .bind(sender_id)
    .bind(body)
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
        body: body.to_string(),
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

    if !hub.is_online(counterpart_id).await {
        let link = format!("/chat?room={room_id}");
        let _ = notification_service::create_notification(
            pool,
            counterpart_id,
            "chat_message",
            &format!("New message from {sender_name}"),
            &preview,
            Some(&link),
        )
        .await;
    }

    Ok(dto)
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
