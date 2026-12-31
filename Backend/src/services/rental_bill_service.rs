//! The monthly bills of rented rooms. The money goes straight to the owner's PromptPay account, so
//! nobody but the owner can say that it arrived.

use crate::dto::rental::{
    BillExtra, DecideBillRequest, Rental, RentalBill, RentalBillDetail, SaveBillRequest,
};
use crate::error::{AppError, AppResult};
use crate::services::rental_notice::RentalNews;
use crate::services::rental_service::{find, find_as_owner, link, tell, today};
use crate::utils::mailer::Mailer;
use crate::utils::promptpay;
use chrono::{Datelike, Duration, Months, NaiveDate};
use sha2::{Digest, Sha256};
use sqlx::types::Json;
use sqlx::PgPool;
use uuid::Uuid;

const COLUMNS: &str = "id, rental_id, month, rent, water_from, water_to, water_rate, water_amount, power_from, power_to,
    power_rate, power_amount, extras, total, status, due_on, issued_at, slip IS NOT NULL AS has_slip, slip_at,
    note, paid_at, paid_how";
const MAX_TOTAL: i64 = 100_000_000;
/// How long before its end a contract is brought up
const ENDING_DAYS: i64 = 30;

pub fn first_of_month(day: NaiveDate) -> NaiveDate {
    day.with_day(1).expect("every month has a first day")
}

pub fn bill_link(id: Uuid) -> String {
    format!("/rentals/bills/{id}")
}

pub async fn of_rental(pool: &PgPool, rental: &Rental) -> AppResult<Vec<RentalBill>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM rental_bills WHERE rental_id = $1 AND ($2 OR status <> 'draft')
         ORDER BY month DESC, created_at DESC LIMIT 60"
    ))
    .bind(rental.id)
    .bind(rental.is_owner)
    .fetch_all(pool)
    .await?)
}

/// For each rental, the oldest bill that still needs someone
pub async fn oldest_open(pool: &PgPool, user_id: Uuid, rentals: &[Uuid]) -> AppResult<Vec<RentalBill>> {
    Ok(sqlx::query_as(&format!(
        "SELECT DISTINCT ON (rental_id) {COLUMNS} FROM rental_bills
         WHERE rental_id = ANY($1) AND (status IN ('waiting', 'checking', 'rejected') OR
               (status = 'draft' AND rental_id IN (SELECT id FROM rentals WHERE owner_id = $2)))
         ORDER BY rental_id, month"
    ))
    .bind(rentals)
    .bind(user_id)
    .fetch_all(pool)
    .await?)
}

async fn find_bill(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<(RentalBill, Rental)> {
    let missing = || AppError::NotFound("Bill not found".to_string());
    let bill: RentalBill = sqlx::query_as(&format!("SELECT {COLUMNS} FROM rental_bills WHERE id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(missing)?;
    let rental = find(pool, user_id, bill.rental_id).await.map_err(|_| missing())?;
    if bill.status == "draft" && !rental.is_owner {
        return Err(missing());
    }
    Ok((bill, rental))
}

async fn find_as_bill_owner(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<(RentalBill, Rental)> {
    let (bill, rental) = find_bill(pool, user_id, id).await?;
    if !rental.is_owner {
        return Err(AppError::Forbidden("Only the owner can do this".to_string()));
    }
    Ok((bill, rental))
}

pub async fn detail(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<RentalBillDetail> {
    let (mut bill, rental) = find_bill(pool, user_id, id).await?;
    if bill.status == "draft" {
        let (water, power) = meters_before(pool, &rental, bill.month).await?;
        bill.water_from = bill.water_from.or(rental.water_rate.map(|_| water));
        bill.power_from = bill.power_from.or(rental.power_rate.map(|_| power));
    }
    let open = matches!(bill.status.as_str(), "waiting" | "rejected");
    let qr_payload = open.then(|| promptpay::payload(&rental.promptpay_id, i64::from(bill.total))).flatten();
    Ok(RentalBillDetail { bill, rental, qr_payload })
}

/// Water and electricity as the bill before `month` left them, or as they were on moving in
async fn meters_before(pool: &PgPool, rental: &Rental, month: NaiveDate) -> AppResult<(i32, i32)> {
    let (water, power): (Option<i32>, Option<i32>) = sqlx::query_as(
        "SELECT (ARRAY_AGG(water_to ORDER BY month DESC) FILTER (WHERE water_to IS NOT NULL))[1],
                (ARRAY_AGG(power_to ORDER BY month DESC) FILTER (WHERE power_to IS NOT NULL))[1]
         FROM rental_bills WHERE rental_id = $1 AND month < $2 AND status <> 'cancelled'",
    )
    .bind(rental.id)
    .bind(month)
    .fetch_one(pool)
    .await?;
    Ok((water.unwrap_or(rental.water_start), power.unwrap_or(rental.power_start)))
}

/// One meter on a bill
#[derive(Default, Debug, PartialEq)]
struct Meter {
    from: Option<i32>,
    to: Option<i32>,
    rate: Option<i32>,
    amount: i64,
}

impl Meter {
    fn read(rate: Option<i32>, from: i32, to: Option<i32>, issue: bool) -> AppResult<Self> {
        let wrong = |text: &str| AppError::Validation(text.to_string(), None);
        let Some(rate) = rate else { return Ok(Self::default()) };
        let Some(to) = to else {
            if issue {
                return Err(wrong("Enter the meters before you send the bill"));
            }
            return Ok(Self { from: Some(from), to: None, rate: Some(rate), amount: 0 });
        };
        if to < from {
            return Err(wrong("The new meter number is lower than the last one"));
        }
        // To the nearest baht
        let amount = (i64::from(to - from) * i64::from(rate) + 50) / 100;
        Ok(Self { from: Some(from), to: Some(to), rate: Some(rate), amount })
    }
}

struct Written {
    water: Meter,
    power: Meter,
    extras: Vec<BillExtra>,
    total: i32,
}

/// Adds a bill up. `rental` gives the rates, `before` the meters of the last bill.
fn add_up(rental: &Rental, before: (i32, i32), req: &SaveBillRequest) -> AppResult<Written> {
    let water = Meter::read(rental.water_rate, req.water_from.unwrap_or(before.0), req.water_to, req.issue)?;
    let power = Meter::read(rental.power_rate, req.power_from.unwrap_or(before.1), req.power_to, req.issue)?;
    let extras: Vec<BillExtra> = req
        .extras
        .iter()
        .map(|e| BillExtra { label: e.label.trim().to_string(), amount: e.amount })
        .filter(|e| e.amount != 0)
        .collect();
    if extras.iter().any(|e| e.label.is_empty()) {
        return Err(AppError::Validation("Say what each item is for".to_string(), None));
    }
    let total = i64::from(req.rent)
        + water.amount
        + power.amount
        + extras.iter().map(|e| i64::from(e.amount)).sum::<i64>();
    if !(1..=MAX_TOTAL).contains(&total) {
        return Err(AppError::Validation("The total must be above zero".to_string(), None));
    }
    Ok(Written { water, power, extras, total: total as i32 })
}

/// A bill by hand, for example the first part of a month or the last meters
pub async fn create(
    pool: &PgPool,
    mailer: &Mailer,
    owner_id: Uuid,
    rental_id: Uuid,
    req: SaveBillRequest,
) -> AppResult<RentalBill> {
    let rental = find_as_owner(pool, owner_id, rental_id).await?;
    let month = first_of_month(req.month.unwrap_or_else(today));
    if month < first_of_month(rental.starts_on) || month > today() + Months::new(2) {
        return Err(AppError::Validation("This month is outside the rental".to_string(), None));
    }
    let bill = add_up(&rental, meters_before(pool, &rental, month).await?, &req)?;
    let due_on = req.due_on.unwrap_or_else(|| today() + Duration::days(i64::from(rental.days_to_pay)));
    let saved: Option<RentalBill> = sqlx::query_as(&format!(
        r#"
        INSERT INTO rental_bills (rental_id, month, rent, water_from, water_to, water_rate, water_amount,
                                  power_from, power_to, power_rate, power_amount, extras, total, due_on, status, issued_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                CASE WHEN $15 THEN 'waiting' ELSE 'draft' END, CASE WHEN $15 THEN NOW() END)
        ON CONFLICT (rental_id, month) WHERE status <> 'cancelled' DO NOTHING
        RETURNING {COLUMNS}
        "#
    ))
    .bind(rental_id)
    .bind(month)
    .bind(req.rent)
    .bind(bill.water.from)
    .bind(bill.water.to)
    .bind(bill.water.rate)
    .bind(bill.water.amount as i32)
    .bind(bill.power.from)
    .bind(bill.power.to)
    .bind(bill.power.rate)
    .bind(bill.power.amount as i32)
    .bind(Json(bill.extras))
    .bind(bill.total)
    .bind(due_on)
    .bind(req.issue)
    .fetch_optional(pool)
    .await?;
    let saved = saved.ok_or_else(|| AppError::Conflict("This month already has a bill".to_string()))?;
    if req.issue {
        let news = RentalNews::Bill { total: saved.total, due: saved.due_on, changed: false };
        tell(pool, mailer, rental.tenant_id, &rental.room, bill_link(saved.id), news).await;
    }
    Ok(saved)
}

/// The meters of a draft, or a correction while nobody has paid
pub async fn update(
    pool: &PgPool,
    mailer: &Mailer,
    owner_id: Uuid,
    id: Uuid,
    mut req: SaveBillRequest,
) -> AppResult<RentalBill> {
    let (old, mut rental) = find_as_bill_owner(pool, owner_id, id).await?;
    let was_sent = old.status != "draft";
    req.issue |= was_sent;
    if was_sent {
        // A bill that went out keeps its rates
        (rental.water_rate, rental.power_rate) = (old.water_rate, old.power_rate);
    }
    let before = meters_before(pool, &rental, old.month).await?;
    let before = (old.water_from.unwrap_or(before.0), old.power_from.unwrap_or(before.1));
    let bill = add_up(&rental, before, &req)?;
    // Units between the two numbers would be charged twice, or never
    let gap: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM rental_bills WHERE rental_id = $1 AND month > $2 AND status NOT IN ('draft', 'cancelled')
         AND ((water_from IS NOT NULL AND $3::int IS NOT NULL AND water_from < $3)
           OR (power_from IS NOT NULL AND $4::int IS NOT NULL AND power_from < $4)))",
    )
    .bind(rental.id)
    .bind(old.month)
    .bind(bill.water.to)
    .bind(bill.power.to)
    .fetch_one(pool)
    .await?;
    if gap {
        return Err(AppError::Conflict("A later bill already starts from a lower meter number".to_string()));
    }
    let saved: Option<RentalBill> = sqlx::query_as(&format!(
        r#"
        UPDATE rental_bills SET rent = $2, water_from = $3, water_to = $4, water_rate = $5, water_amount = $6,
               power_from = $7, power_to = $8, power_rate = $9, power_amount = $10, extras = $11, total = $12,
               due_on = $13, status = CASE WHEN $14 THEN 'waiting' ELSE 'draft' END,
               issued_at = CASE WHEN $14 THEN COALESCE(issued_at, NOW()) END,
               slip = NULL, slip_hash = NULL, slip_at = NULL, note = NULL,
               reminded = CASE WHEN due_on = $13 THEN reminded ELSE 0 END
        WHERE id = $1 AND status IN ('draft', 'waiting', 'rejected') RETURNING {COLUMNS}
        "#
    ))
    .bind(id)
    .bind(req.rent)
    .bind(bill.water.from)
    .bind(bill.water.to)
    .bind(bill.water.rate)
    .bind(bill.water.amount as i32)
    .bind(bill.power.from)
    .bind(bill.power.to)
    .bind(bill.power.rate)
    .bind(bill.power.amount as i32)
    .bind(Json(bill.extras))
    .bind(bill.total)
    .bind(req.due_on.unwrap_or(if was_sent { old.due_on } else { today() + Duration::days(i64::from(rental.days_to_pay)) }))
    .bind(req.issue)
    .fetch_optional(pool)
    .await?;
    let saved = saved.ok_or_else(|| AppError::Conflict("This bill was already paid or cancelled".to_string()))?;
    if req.issue {
        let news = RentalNews::Bill { total: saved.total, due: saved.due_on, changed: was_sent };
        tell(pool, mailer, rental.tenant_id, &rental.room, bill_link(id), news).await;
    }
    Ok(saved)
}

/// `slip` is a photo that was already checked and shrunk
pub async fn send_slip(pool: &PgPool, mailer: &Mailer, user_id: Uuid, id: Uuid, slip: Vec<u8>) -> AppResult<RentalBill> {
    let (_, rental) = find_bill(pool, user_id, id).await?;
    if rental.is_owner {
        return Err(AppError::Forbidden("Only the tenant sends a slip".to_string()));
    }
    let hash = hex::encode(Sha256::digest(&slip));
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM rental_bills WHERE slip_hash = $1 AND id <> $2 AND status IN ('checking', 'paid'))",
    )
    .bind(&hash)
    .bind(id)
    .fetch_one(pool)
    .await?;
    if used {
        return Err(AppError::Conflict("This slip was already used for another bill".to_string()));
    }
    let bill: RentalBill = sqlx::query_as(&format!(
        "UPDATE rental_bills SET slip = $2, slip_hash = $3, slip_at = NOW(), status = 'checking', note = NULL
         WHERE id = $1 AND status IN ('waiting', 'rejected') RETURNING {COLUMNS}"
    ))
    .bind(id)
    .bind(slip)
    .bind(hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::BadRequest("This bill does not wait for a slip".to_string()))?;
    let news = RentalNews::Slip { total: bill.total };
    tell(pool, mailer, Some(rental.owner_id), &rental.room, bill_link(id), news).await;
    Ok(bill)
}

pub async fn slip(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<Vec<u8>> {
    find_bill(pool, user_id, id).await?;
    let slip: Option<Vec<u8>> = sqlx::query_scalar("SELECT slip FROM rental_bills WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await?;
    slip.ok_or_else(|| AppError::NotFound("This bill has no slip".to_string()))
}

pub async fn decide(pool: &PgPool, mailer: &Mailer, owner_id: Uuid, id: Uuid, req: DecideBillRequest) -> AppResult<RentalBill> {
    let (_, rental) = find_as_bill_owner(pool, owner_id, id).await?;
    let note = req.note.as_deref().map(str::trim).filter(|n| !n.is_empty());
    if !req.approve && note.is_none() {
        return Err(AppError::Validation("Say why the slip is turned down".to_string(), None));
    }
    let bill: RentalBill = sqlx::query_as(&format!(
        "UPDATE rental_bills SET status = CASE WHEN $2 THEN 'paid' ELSE 'rejected' END,
                paid_at = CASE WHEN $2 THEN NOW() END, paid_how = CASE WHEN $2 THEN 'slip' END,
                note = CASE WHEN $2 THEN NULL ELSE $3 END
         WHERE id = $1 AND status = 'checking' RETURNING {COLUMNS}"
    ))
    .bind(id)
    .bind(req.approve)
    .bind(note)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Conflict("There is no slip to check on this bill".to_string()))?;
    let news = match note {
        Some(note) if !req.approve => RentalNews::SlipRejected { note },
        _ => RentalNews::Paid { total: bill.total },
    };
    tell(pool, mailer, rental.tenant_id, &rental.room, bill_link(id), news).await;
    Ok(bill)
}

/// The tenant paid without a slip here: in cash, or by a transfer the owner sees in their account
pub async fn mark_paid(pool: &PgPool, mailer: &Mailer, owner_id: Uuid, id: Uuid, how: &str) -> AppResult<RentalBill> {
    if !matches!(how, "cash" | "transfer") {
        return Err(AppError::Validation("how must be cash or transfer".to_string(), None));
    }
    let (_, rental) = find_as_bill_owner(pool, owner_id, id).await?;
    let bill: RentalBill = sqlx::query_as(&format!(
        "UPDATE rental_bills SET status = 'paid', paid_at = NOW(), paid_how = $2, note = NULL
         WHERE id = $1 AND status IN ('waiting', 'rejected') RETURNING {COLUMNS}"
    ))
    .bind(id)
    .bind(how)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Conflict("This bill does not wait for a payment".to_string()))?;
    let news = RentalNews::Paid { total: bill.total };
    tell(pool, mailer, rental.tenant_id, &rental.room, bill_link(id), news).await;
    Ok(bill)
}

pub async fn cancel(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<RentalBill> {
    find_as_bill_owner(pool, owner_id, id).await?;
    sqlx::query_as(&format!(
        "UPDATE rental_bills SET status = 'cancelled', slip = NULL, slip_hash = NULL
         WHERE id = $1 AND status IN ('draft', 'waiting', 'rejected') RETURNING {COLUMNS}"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Conflict("A bill that was paid cannot be cancelled".to_string()))
}

#[derive(sqlx::FromRow)]
struct Due {
    id: Uuid,
    owner_id: Uuid,
    tenant_id: Option<Uuid>,
    room: String,
    rent: i32,
    metered: bool,
    days_to_pay: i16,
    next_bill_on: NaiveDate,
}

#[derive(sqlx::FromRow)]
struct Reminder {
    id: Uuid,
    total: i32,
    due_on: NaiveDate,
    reminded: i16,
    owner_id: Uuid,
    tenant_id: Option<Uuid>,
    room: String,
}

/// Writes the bills of the day, reminds of the ones that are due and of contracts that end soon.
/// Each step marks what it did in the same statement, so running it again changes nothing.
pub async fn run(pool: &PgPool, mailer: &Mailer, today: NaiveDate) -> AppResult<()> {
    let due: Vec<Due> = sqlx::query_as(
        "SELECT id, owner_id, tenant_id, room, rent, water_rate IS NOT NULL OR power_rate IS NOT NULL AS metered,
                days_to_pay, next_bill_on
         FROM rentals WHERE ended_on IS NULL AND next_bill_on <= $1 ORDER BY next_bill_on LIMIT 1000",
    )
    .bind(today)
    .fetch_all(pool)
    .await?;
    for r in due {
        let due_on = today + Duration::days(i64::from(r.days_to_pay));
        let mut tx = pool.begin().await?;
        let moved = sqlx::query("UPDATE rentals SET next_bill_on = $2 WHERE id = $1 AND next_bill_on = $3 AND ended_on IS NULL")
            .bind(r.id)
            .bind(r.next_bill_on + Months::new(1))
            .bind(r.next_bill_on)
            .execute(&mut *tx)
            .await?;
        if moved.rows_affected() == 0 {
            continue;
        }
        // The owner may have written this month's bill already
        let bill: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO rental_bills (rental_id, month, rent, total, due_on, status, issued_at)
             VALUES ($1, $2, $3, $3, $4, CASE WHEN $5 THEN 'draft' ELSE 'waiting' END, CASE WHEN $5 THEN NULL ELSE NOW() END)
             ON CONFLICT (rental_id, month) WHERE status <> 'cancelled' DO NOTHING RETURNING id",
        )
        .bind(r.id)
        .bind(first_of_month(r.next_bill_on))
        .bind(r.rent)
        .bind(due_on)
        .bind(r.metered)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        match bill {
            Some(bill) if r.metered => {
                tell(pool, mailer, Some(r.owner_id), &r.room, bill_link(bill), RentalNews::ReadMeters).await;
            }
            Some(bill) => {
                let news = RentalNews::Bill { total: r.rent, due: due_on, changed: false };
                tell(pool, mailer, r.tenant_id, &r.room, bill_link(bill), news).await;
            }
            None => {}
        }
    }

    let reminders: Vec<Reminder> = sqlx::query_as(
        r#"
        UPDATE rental_bills b SET reminded = CASE WHEN b.due_on < $1 THEN 2 ELSE 1 END
        FROM rentals r
        WHERE r.id = b.rental_id AND b.status IN ('waiting', 'rejected')
          AND ((b.due_on < $1 AND b.reminded < 2) OR (b.due_on <= $1 + 1 AND b.reminded < 1))
        RETURNING b.id, b.total, b.due_on, b.reminded, r.owner_id, r.tenant_id, r.room
        "#,
    )
    .bind(today)
    .fetch_all(pool)
    .await?;
    for b in reminders {
        let (total, due) = (b.total, b.due_on);
        if b.reminded == 2 {
            tell(pool, mailer, Some(b.owner_id), &b.room, bill_link(b.id), RentalNews::Late { total, due }).await;
            tell(pool, mailer, b.tenant_id, &b.room, bill_link(b.id), RentalNews::Late { total, due }).await;
        } else {
            tell(pool, mailer, b.tenant_id, &b.room, bill_link(b.id), RentalNews::DueSoon { total, due }).await;
        }
    }

    let ending: Vec<(Uuid, Uuid, Option<Uuid>, String, NaiveDate)> = sqlx::query_as(
        "UPDATE rentals SET ending_told = TRUE
         WHERE ended_on IS NULL AND NOT ending_told AND ends_on BETWEEN $1 AND $2
         RETURNING id, owner_id, tenant_id, room, ends_on",
    )
    .bind(today)
    .bind(today + Duration::days(ENDING_DAYS))
    .fetch_all(pool)
    .await?;
    for (id, owner, tenant, room, day) in ending {
        for who in [Some(owner), tenant] {
            tell(pool, mailer, who, &room, link(id), RentalNews::Ending { day }).await;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meter_is_charged_to_the_nearest_baht() {
        let read = |from, to, rate| Meter::read(Some(rate), from, Some(to), true).unwrap().amount;
        assert_eq!(read(100, 112, 1800), 216);
        assert_eq!(read(0, 1, 749), 7);
        assert_eq!(read(0, 1, 750), 8);
        assert_eq!(read(0, 99_999_999, 100_000), 99_999_999_000, "no overflow");
        assert!(Meter::read(Some(700), 10, Some(9), true).is_err());
        assert!(Meter::read(Some(700), 10, None, true).is_err(), "the tenant cannot pay without a number");
        assert_eq!(Meter::read(Some(700), 10, None, false).unwrap().amount, 0);
        assert_eq!(Meter::read(None, 10, Some(20), true).unwrap(), Meter::default());
    }
}
