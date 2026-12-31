//! Rental care: the contract between an owner and a tenant, its files and the tenant's invitation.
//! Only those two ever see a rental. For everyone else it does not exist, admins included.

use crate::dto::rental::{
    EndRentalRequest, InvitePreview, Rental, RentalBill, RentalDetail, RentalFile, RentalInvite, RentalItem,
    RentalList, RentalMonth, SaveRentalRequest,
};
use crate::error::{AppError, AppResult};
use crate::services::notice::Notice;
use crate::services::notification_service::notify_or_log;
use crate::services::property_service::ensure_owner;
use crate::services::rental_bill_service::{self, first_of_month};
use crate::services::rental_notice::RentalNews;
use crate::services::rental_repair_service;
use crate::utils::jwt::{generate_opaque_token, hash_token};
use crate::utils::mailer::Mailer;
use crate::utils::promptpay;
use crate::utils::upload::{private_photo, MAX_IMAGE_BYTES};
use chrono::{DateTime, Datelike, Duration, FixedOffset, Months, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

const MAX_OPEN_RENTALS: i64 = 300;
const MAX_FILES: i64 = 10;
const INVITE_DAYS: i64 = 14;

const RENTAL: &str = r#"
    SELECT r.id, r.owner_id, r.tenant_id, r.owner_id = $1 AS is_owner, r.tenant_id IS NOT NULL AS tenant_joined,
           CASE WHEN r.invite_until > NOW() THEN r.invite_until END AS invite_until,
           r.property_id, p.slug AS property_slug, r.room, o.display_name AS owner_name, r.tenant_name,
           r.tenant_phone, r.rent, r.deposit, r.water_rate, r.power_rate, r.water_start, r.power_start,
           r.bill_day, r.days_to_pay, r.promptpay_id, r.starts_on, r.ends_on, r.next_bill_on, r.ended_on,
           r.deposit_returned, r.end_note
    FROM rentals r JOIN users o ON o.id = r.owner_id LEFT JOIN properties p ON p.id = r.property_id
"#;

/// Bills follow the calendar in Thailand, wherever the server is.
pub fn today() -> NaiveDate {
    Utc::now()
        .with_timezone(&FixedOffset::east_opt(7 * 3600).expect("a real offset"))
        .date_naive()
}

/// The first bill day after `day`
pub fn bill_day_after(day: NaiveDate, bill_day: i16) -> NaiveDate {
    let this_month = day.with_day(bill_day as u32).expect("bill days end at 28");
    if this_month > day { this_month } else { this_month + Months::new(1) }
}

pub fn link(rental_id: Uuid) -> String {
    format!("/rentals/{rental_id}")
}

/// Tells one side in the app, on their devices and by mail
pub async fn tell(pool: &PgPool, mailer: &Mailer, user_id: Option<Uuid>, room: &str, link: String, news: RentalNews<'_>) {
    let Some(user_id) = user_id else { return };
    let notice = Notice::Rental { room, link, news };
    if let Some(reader) = notify_or_log(pool, user_id, &notice).await {
        mailer.send_notice(&reader.email, reader.lang(), &notice);
    }
}

pub async fn find(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<Rental> {
    sqlx::query_as(&format!("{RENTAL} WHERE r.id = $2 AND $1 IN (r.owner_id, r.tenant_id)"))
        .bind(user_id)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Rental not found".to_string()))
}

pub async fn find_as_owner(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<Rental> {
    let rental = find(pool, user_id, id).await?;
    if !rental.is_owner {
        return Err(AppError::Forbidden("Only the owner can do this".to_string()));
    }
    Ok(rental)
}

pub async fn list(pool: &PgPool, user_id: Uuid) -> AppResult<RentalList> {
    let rentals: Vec<Rental> = sqlx::query_as(&format!(
        "{RENTAL} WHERE $1 IN (r.owner_id, r.tenant_id) ORDER BY r.ended_on DESC NULLS FIRST, r.room LIMIT 500"
    ))
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let ids: Vec<Uuid> = rentals.iter().map(|r| r.id).collect();
    let mut open_bills: Vec<RentalBill> = rental_bill_service::oldest_open(pool, user_id, &ids).await?;
    let repairs: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT rental_id, COUNT(*) FROM rental_repairs
         WHERE rental_id = ANY($1) AND status IN ('new', 'planned') GROUP BY rental_id",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let month: RentalMonth = sqlx::query_as(
        r#"
        SELECT COALESCE(SUM(b.total) FILTER (WHERE b.month = $2), 0) AS billed,
               COALESCE(SUM(b.total) FILTER (WHERE b.month = $2 AND b.status = 'paid'), 0) AS received,
               COALESCE(SUM(b.total) FILTER (WHERE b.due_on < $3 AND b.status IN ('waiting', 'rejected')), 0) AS late
        FROM rental_bills b JOIN rentals r ON r.id = b.rental_id
        WHERE r.owner_id = $1 AND b.status NOT IN ('draft', 'cancelled')
        "#,
    )
    .bind(user_id)
    .bind(first_of_month(today()))
    .bind(today())
    .fetch_one(pool)
    .await?;
    let items = rentals
        .into_iter()
        .map(|rental| RentalItem {
            open_bill: open_bills
                .iter()
                .position(|b| b.rental_id == rental.id)
                .map(|at| open_bills.swap_remove(at)),
            open_repairs: repairs.iter().find(|(id, _)| *id == rental.id).map_or(0, |(_, n)| *n),
            rental,
        })
        .collect();
    Ok(RentalList { items, this_month: month })
}

pub async fn detail(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<RentalDetail> {
    let rental = find(pool, user_id, id).await?;
    let bills = rental_bill_service::of_rental(pool, &rental).await?;
    let repairs = rental_repair_service::of_rental(pool, id).await?;
    let files = sqlx::query_as(
        "SELECT id, name, mime, OCTET_LENGTH(bytes) AS size, created_at FROM rental_files
         WHERE rental_id = $1 ORDER BY created_at",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(RentalDetail { rental, bills, repairs, files })
}

fn check(req: &SaveRentalRequest) -> AppResult<()> {
    let wrong = |text: &str| Err(AppError::Validation(text.to_string(), None));
    if req.room.trim().is_empty() || req.tenant_name.trim().is_empty() {
        return wrong("Room and tenant name are needed");
    }
    if !promptpay::is_valid_id(&req.promptpay_id) {
        return wrong("PromptPay ID must be a mobile number, an ID or tax number, or an e-wallet");
    }
    if req.ends_on.is_some_and(|end| end <= req.starts_on) {
        return wrong("The contract must end after it starts");
    }
    let years = (req.starts_on.year(), req.ends_on.map_or(2500, |d| d.year()));
    if years.0 < 1990 || years.0 > today().year() + 5 || years.1 > 2500 {
        return wrong("Check the year. It is written the international way");
    }
    Ok(())
}

pub async fn create(pool: &PgPool, owner_id: Uuid, req: SaveRentalRequest) -> AppResult<Rental> {
    check(&req)?;
    if let Some(property_id) = req.property_id {
        ensure_owner(pool, property_id, owner_id).await?;
    }
    let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM rentals WHERE owner_id = $1 AND ended_on IS NULL")
        .bind(owner_id)
        .fetch_one(pool)
        .await?;
    if open >= MAX_OPEN_RENTALS {
        return Err(AppError::BadRequest(format!("Maximum of {MAX_OPEN_RENTALS} rentals per account")));
    }
    // The first bill comes on the next bill day. What was paid on moving in is not billed again
    let next_bill_on = bill_day_after(today().max(req.starts_on - Duration::days(1)), req.bill_day);
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO rentals (owner_id, property_id, room, tenant_name, tenant_phone, rent, deposit, water_rate,
                             power_rate, water_start, power_start, bill_day, days_to_pay, promptpay_id,
                             starts_on, ends_on, next_bill_on)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17) RETURNING id
        "#,
    )
    .bind(owner_id)
    .bind(req.property_id)
    .bind(req.room.trim())
    .bind(req.tenant_name.trim())
    .bind(req.tenant_phone.trim())
    .bind(req.rent)
    .bind(req.deposit)
    .bind(req.water_rate)
    .bind(req.power_rate)
    .bind(req.water_start)
    .bind(req.power_start)
    .bind(req.bill_day)
    .bind(req.days_to_pay)
    .bind(req.promptpay_id.trim())
    .bind(req.starts_on)
    .bind(req.ends_on)
    .bind(next_bill_on)
    .fetch_one(pool)
    .await?;
    find(pool, owner_id, id).await
}

/// New terms count from the next bill. Bills that are already written keep theirs.
pub async fn update(pool: &PgPool, owner_id: Uuid, id: Uuid, req: SaveRentalRequest) -> AppResult<Rental> {
    let old = find_as_owner(pool, owner_id, id).await?;
    still_running(&old)?;
    check(&req)?;
    if let Some(property_id) = req.property_id.filter(|p| Some(*p) != old.property_id) {
        ensure_owner(pool, property_id, owner_id).await?;
    }
    let mut next_bill_on = old.next_bill_on;
    if req.bill_day != old.bill_day || req.starts_on != old.starts_on {
        next_bill_on = bill_day_after(today().max(req.starts_on - Duration::days(1)), req.bill_day);
        let billed: Vec<NaiveDate> =
            sqlx::query_scalar("SELECT month FROM rental_bills WHERE rental_id = $1 AND status <> 'cancelled'")
                .bind(id)
                .fetch_all(pool)
                .await?;
        while billed.contains(&first_of_month(next_bill_on)) {
            next_bill_on = next_bill_on + Months::new(1);
        }
    }
    sqlx::query(
        r#"
        UPDATE rentals SET property_id = $2, room = $3, tenant_name = $4, tenant_phone = $5, rent = $6, deposit = $7,
               water_rate = $8, power_rate = $9, water_start = $10, power_start = $11, bill_day = $12,
               days_to_pay = $13, promptpay_id = $14, starts_on = $15, ends_on = $16, next_bill_on = $17,
               ending_told = ending_told AND ends_on IS NOT DISTINCT FROM $16
        WHERE id = $1 AND ended_on IS NULL
        "#,
    )
    .bind(id)
    .bind(req.property_id)
    .bind(req.room.trim())
    .bind(req.tenant_name.trim())
    .bind(req.tenant_phone.trim())
    .bind(req.rent)
    .bind(req.deposit)
    .bind(req.water_rate)
    .bind(req.power_rate)
    .bind(req.water_start)
    .bind(req.power_start)
    .bind(req.bill_day)
    .bind(req.days_to_pay)
    .bind(req.promptpay_id.trim())
    .bind(req.starts_on)
    .bind(req.ends_on)
    .bind(next_bill_on)
    .execute(pool)
    .await?;
    find(pool, owner_id, id).await
}

pub fn still_running(rental: &Rental) -> AppResult<()> {
    if rental.ended_on.is_some() {
        return Err(AppError::Conflict("This rental has ended".to_string()));
    }
    Ok(())
}

/// For one that was entered by mistake. Once money or a tenant is involved it can only end.
pub async fn remove(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<()> {
    find_as_owner(pool, owner_id, id).await?;
    let done = sqlx::query(
        "DELETE FROM rentals r WHERE r.id = $1 AND r.tenant_id IS NULL AND NOT EXISTS
         (SELECT 1 FROM rental_bills b WHERE b.rental_id = r.id AND b.status IN ('checking', 'paid'))",
    )
    .bind(id)
    .execute(pool)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("This rental is in use. End it instead".to_string()));
    }
    Ok(())
}

/// A new link. The one before it stops working.
pub async fn invite(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<RentalInvite> {
    still_running(&find_as_owner(pool, owner_id, id).await?)?;
    let code = generate_opaque_token();
    let until: Option<DateTime<Utc>> = sqlx::query_scalar(
        "UPDATE rentals SET invite_hash = $2, invite_until = $3 WHERE id = $1 AND tenant_id IS NULL RETURNING invite_until",
    )
    .bind(id)
    .bind(hash_token(&code))
    .bind(Utc::now() + Duration::days(INVITE_DAYS))
    .fetch_optional(pool)
    .await?;
    let until = until.ok_or_else(|| AppError::Conflict("The tenant already joined".to_string()))?;
    Ok(RentalInvite { code, until })
}

fn no_invite() -> AppError {
    AppError::NotFound("This invitation is no longer valid. Ask the owner for a new link".to_string())
}

pub async fn preview(pool: &PgPool, code: &str) -> AppResult<InvitePreview> {
    sqlx::query_as(
        "SELECT r.room, o.display_name AS owner_name, r.tenant_name, r.rent, r.starts_on
         FROM rentals r JOIN users o ON o.id = r.owner_id
         WHERE r.invite_hash = $1 AND r.invite_until > NOW() AND r.tenant_id IS NULL AND r.ended_on IS NULL",
    )
    .bind(hash_token(code))
    .fetch_optional(pool)
    .await?
    .ok_or_else(no_invite)
}

pub async fn join(pool: &PgPool, mailer: &Mailer, user_id: Uuid, code: &str) -> AppResult<Rental> {
    let hash = hash_token(code);
    let own: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM rentals WHERE invite_hash = $1 AND owner_id = $2)")
        .bind(&hash)
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    if own {
        return Err(AppError::BadRequest("This link is for your tenant. Send it to them".to_string()));
    }
    let id: Uuid = sqlx::query_scalar(
        "UPDATE rentals SET tenant_id = $2, invite_hash = NULL, invite_until = NULL
         WHERE invite_hash = $1 AND invite_until > NOW() AND tenant_id IS NULL AND ended_on IS NULL RETURNING id",
    )
    .bind(&hash)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(no_invite)?;
    let rental = find(pool, user_id, id).await?;
    let name: String = sqlx::query_scalar("SELECT display_name FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    let news = RentalNews::Joined { tenant: &name };
    tell(pool, mailer, Some(rental.owner_id), &rental.room, link(id), news).await;
    Ok(rental)
}

/// When the link reached the wrong person
pub async fn unlink_tenant(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<()> {
    find_as_owner(pool, owner_id, id).await?;
    sqlx::query("UPDATE rentals SET tenant_id = NULL WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

pub async fn end(pool: &PgPool, mailer: &Mailer, owner_id: Uuid, id: Uuid, req: EndRentalRequest) -> AppResult<Rental> {
    let rental = find_as_owner(pool, owner_id, id).await?;
    still_running(&rental)?;
    if req.ended_on < rental.starts_on || req.ended_on > today() + Duration::days(60) {
        return Err(AppError::Validation(
            "The last day must be after the first one and at most 60 days ahead".to_string(),
            None,
        ));
    }
    if req.deposit_returned.is_some_and(|back| back > rental.deposit) {
        return Err(AppError::Validation("More than the deposit cannot be returned".to_string(), None));
    }
    let mut tx = pool.begin().await?;
    let done = sqlx::query(
        "UPDATE rentals SET ended_on = $2, deposit_returned = $3, end_note = $4, invite_hash = NULL, invite_until = NULL
         WHERE id = $1 AND ended_on IS NULL",
    )
    .bind(id)
    .bind(req.ended_on)
    .bind(req.deposit_returned)
    .bind(req.note.as_deref().map(str::trim).filter(|n| !n.is_empty()))
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() > 0 {
        sqlx::query("DELETE FROM rental_bills WHERE rental_id = $1 AND status = 'draft'")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    let news = RentalNews::Ended { day: req.ended_on };
    tell(pool, mailer, rental.tenant_id, &rental.room, link(id), news).await;
    find(pool, owner_id, id).await
}

/// What a file is kept as: a photo becomes a JPEG without its hidden data, a PDF stays as it is
async fn as_document(bytes: Vec<u8>) -> AppResult<(Vec<u8>, &'static str)> {
    if !bytes.starts_with(b"%PDF-") {
        return Ok((private_photo(bytes).await?, "image/jpeg"));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest("A file must not exceed 5 MB".to_string()));
    }
    Ok((bytes, "application/pdf"))
}

pub async fn add_file(pool: &PgPool, owner_id: Uuid, id: Uuid, name: &str, bytes: Vec<u8>) -> AppResult<RentalFile> {
    find_as_owner(pool, owner_id, id).await?;
    let (bytes, mime) = as_document(bytes).await?;
    let stem = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let stem = stem.rsplit_once('.').map_or(stem, |(stem, _)| stem);
    let stem: String = stem.chars().filter(|c| !c.is_control() && *c != '"').take(80).collect();
    let stem = if stem.trim().is_empty() { "contract" } else { stem.trim() };
    let name = format!("{stem}.{}", if mime == "image/jpeg" { "jpg" } else { "pdf" });
    let file: Option<RentalFile> = sqlx::query_as(
        "INSERT INTO rental_files (rental_id, name, mime, bytes)
         SELECT $1, $2, $3, $4 WHERE (SELECT COUNT(*) FROM rental_files WHERE rental_id = $1) < $5
         RETURNING id, name, mime, OCTET_LENGTH(bytes) AS size, created_at",
    )
    .bind(id)
    .bind(name)
    .bind(mime)
    .bind(bytes)
    .bind(MAX_FILES)
    .fetch_optional(pool)
    .await?;
    file.ok_or_else(|| AppError::BadRequest(format!("Maximum of {MAX_FILES} files for one rental")))
}

/// Name, kind and content
pub async fn file(pool: &PgPool, user_id: Uuid, id: Uuid, file_id: Uuid) -> AppResult<(String, String, Vec<u8>)> {
    find(pool, user_id, id).await?;
    sqlx::query_as("SELECT name, mime, bytes FROM rental_files WHERE id = $1 AND rental_id = $2")
        .bind(file_id)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("File not found".to_string()))
}

pub async fn remove_file(pool: &PgPool, owner_id: Uuid, id: Uuid, file_id: Uuid) -> AppResult<()> {
    find_as_owner(pool, owner_id, id).await?;
    sqlx::query("DELETE FROM rental_files WHERE id = $1 AND rental_id = $2")
        .bind(file_id)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_next_bill_day() {
        let day = |m, d| NaiveDate::from_ymd_opt(2027, m, d).unwrap();
        assert_eq!(bill_day_after(day(1, 4), 5), day(1, 5));
        assert_eq!(bill_day_after(day(1, 5), 5), day(2, 5), "today is past");
        assert_eq!(bill_day_after(day(1, 31), 28), day(2, 28));
        assert_eq!(bill_day_after(day(12, 31), 1), NaiveDate::from_ymd_opt(2028, 1, 1).unwrap());
    }
}
