//! Repairs in a rented room: either side reports one, the owner plans it and closes it.

use crate::dto::rental::{AnswerRepairRequest, RentalRepair};
use crate::error::{AppError, AppResult};
use crate::services::rental_notice::RentalNews;
use crate::services::rental_service::{find, link, still_running, tell};
use crate::utils::mailer::Mailer;
use sqlx::PgPool;
use uuid::Uuid;

pub const MAX_PHOTOS: usize = 3;
const MAX_OPEN: i64 = 20;

const REPAIR: &str = "SELECT r.id, r.rental_id, r.by_owner, r.title, r.detail, r.status, r.visit_on, r.answer,
           ARRAY(SELECT p.id FROM rental_repair_photos p WHERE p.repair_id = r.id) AS photos, r.created_at, r.updated_at
    FROM rental_repairs r";

pub async fn of_rental(pool: &PgPool, rental_id: Uuid) -> AppResult<Vec<RentalRepair>> {
    Ok(sqlx::query_as(&format!(
        "{REPAIR} WHERE r.rental_id = $1 ORDER BY r.status IN ('new', 'planned') DESC, r.created_at DESC LIMIT 100"
    ))
    .bind(rental_id)
    .fetch_all(pool)
    .await?)
}

async fn find_repair(pool: &PgPool, id: Uuid) -> AppResult<RentalRepair> {
    sqlx::query_as(&format!("{REPAIR} WHERE r.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(missing)
}

fn missing() -> AppError {
    AppError::NotFound("Repair not found".to_string())
}

/// `photos` were already checked and shrunk
pub async fn create(
    pool: &PgPool,
    mailer: &Mailer,
    user_id: Uuid,
    rental_id: Uuid,
    title: &str,
    detail: &str,
    photos: Vec<Vec<u8>>,
) -> AppResult<RentalRepair> {
    let (title, detail) = (title.trim(), detail.trim());
    if title.is_empty() || title.chars().count() > 120 || detail.chars().count() > 2000 {
        return Err(AppError::Validation(
            "Say what is broken in 1-120 characters, with at most 2,000 for the details".to_string(),
            None,
        ));
    }
    let rental = find(pool, user_id, rental_id).await?;
    still_running(&rental)?;
    let mut tx = pool.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO rental_repairs (rental_id, by_owner, title, detail)
         SELECT $1, $2, $3, $4 WHERE
         (SELECT COUNT(*) FROM rental_repairs WHERE rental_id = $1 AND status IN ('new', 'planned')) < $5 RETURNING id",
    )
    .bind(rental_id)
    .bind(rental.is_owner)
    .bind(title)
    .bind(detail)
    .bind(MAX_OPEN)
    .fetch_optional(&mut *tx)
    .await?;
    let id = id.ok_or_else(|| AppError::BadRequest(format!("{MAX_OPEN} repairs are already open here")))?;
    for photo in photos {
        sqlx::query("INSERT INTO rental_repair_photos (repair_id, bytes) VALUES ($1, $2)")
            .bind(id)
            .bind(photo)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    let other = if rental.is_owner { rental.tenant_id } else { Some(rental.owner_id) };
    tell(pool, mailer, other, &rental.room, link(rental_id), RentalNews::Repair { title }).await;
    find_repair(pool, id).await
}

pub async fn answer(
    pool: &PgPool,
    mailer: &Mailer,
    user_id: Uuid,
    id: Uuid,
    req: AnswerRepairRequest,
) -> AppResult<RentalRepair> {
    let repair = find_repair(pool, id).await?;
    let rental = find(pool, user_id, repair.rental_id).await.map_err(|_| missing())?;
    if !matches!(req.status.as_str(), "planned" | "done" | "cancelled") {
        return Err(AppError::Validation("status must be planned, done or cancelled".to_string(), None));
    }
    if !rental.is_owner && req.status != "cancelled" {
        return Err(AppError::Forbidden("Only the owner can plan or close a repair".to_string()));
    }
    let answer = if rental.is_owner { req.answer.trim() } else { &repair.answer };
    let done = sqlx::query(
        "UPDATE rental_repairs SET status = $2, visit_on = $3, answer = $4, updated_at = NOW()
         WHERE id = $1 AND status IN ('new', 'planned')",
    )
    .bind(id)
    .bind(&req.status)
    .bind(if rental.is_owner { req.visit_on } else { repair.visit_on })
    .bind(answer)
    .execute(pool)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("This repair is already closed".to_string()));
    }
    let other = if rental.is_owner { rental.tenant_id } else { Some(rental.owner_id) };
    let news = RentalNews::RepairAnswered {
        title: &repair.title,
        status: &req.status,
        visit_on: req.visit_on.filter(|_| req.status == "planned"),
        answer: if rental.is_owner { answer } else { "" },
    };
    tell(pool, mailer, other, &rental.room, link(rental.id), news).await;
    find_repair(pool, id).await
}

pub async fn photo(pool: &PgPool, user_id: Uuid, id: Uuid, photo_id: Uuid) -> AppResult<Vec<u8>> {
    let repair = find_repair(pool, id).await?;
    find(pool, user_id, repair.rental_id).await.map_err(|_| missing())?;
    sqlx::query_scalar("SELECT bytes FROM rental_repair_photos WHERE id = $1 AND repair_id = $2")
        .bind(photo_id)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(missing)
}
