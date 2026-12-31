//! Asks owners whether their listings are still available, and hides those without an answer.

use crate::error::AppResult;
use crate::models::property::PropertyDto;
use crate::services::notice::Notice;
use crate::services::notification_service::notify_or_log;
use crate::services::property_service::{ensure_owner, fetch_by_id_raw};
use crate::utils::mailer::Mailer;
use sqlx::PgPool;
use uuid::Uuid;

const DAYS_TO_ANSWER: i32 = 14;

/// One message for each owner, however many of their listings it is about
type PerOwner = Vec<(Uuid, i64, String)>;

pub async fn run(pool: &PgPool, mailer: &Mailer, every_days: i32) -> AppResult<()> {
    if every_days <= 0 {
        return Ok(());
    }
    // Hide first: a listing that was asked about just now has to wait for its days
    let hidden: PerOwner = sqlx::query_as(
        r#"
        WITH done AS (
            UPDATE properties SET status = 4
            WHERE is_public AND status IN (1, 2) AND asked_at < NOW() - make_interval(days => $1)
            RETURNING owner_id, name
        )
        SELECT owner_id, COUNT(*), MIN(name) FROM done GROUP BY owner_id
        "#,
    )
    .bind(DAYS_TO_ANSWER)
    .fetch_all(pool)
    .await?;
    let asked: PerOwner = sqlx::query_as(
        r#"
        WITH done AS (
            UPDATE properties SET asked_at = NOW()
            WHERE is_public AND status IN (1, 2) AND asked_at IS NULL
              AND confirmed_at < NOW() - make_interval(days => $1)
            RETURNING owner_id, name
        )
        SELECT owner_id, COUNT(*), MIN(name) FROM done GROUP BY owner_id
        "#,
    )
    .bind(every_days)
    .fetch_all(pool)
    .await?;

    let asked = asked.iter().map(|o| (o, false));
    for ((owner_id, count, listing), hidden) in asked.chain(hidden.iter().map(|o| (o, true))) {
        let notice = if hidden {
            Notice::ListingsHidden { listing, count: *count }
        } else {
            Notice::ListingsCheck { listing, count: *count, days: DAYS_TO_ANSWER }
        };
        if let Some(reader) = notify_or_log(pool, *owner_id, &notice).await {
            mailer.send_notice(&reader.email, reader.lang(), &notice);
        }
    }
    Ok(())
}

/// The owner's answer. It also brings back a listing that was hidden.
pub async fn confirm(pool: &PgPool, id: Uuid, user_id: Uuid) -> AppResult<PropertyDto> {
    ensure_owner(pool, id, user_id).await?;
    sqlx::query(
        r#"
        UPDATE properties SET confirmed_at = NOW(), asked_at = NULL,
            status = CASE WHEN status = 4 AND asked_at IS NOT NULL THEN 1 ELSE status END
        WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(PropertyDto::from(fetch_by_id_raw(pool, id, Some(user_id)).await?))
}
