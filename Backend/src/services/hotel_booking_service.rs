//! Hotel bookings made by people signed in here. BFhotel decides; this remembers whose booking it is,
//! keeps the last known state, and tells the guest when something changes.

use crate::dto::hotel::{CancelHotelBookingRequest, CreateHotelBookingRequest};
use crate::error::{AppError, AppResult};
use crate::models::hotel::{
    HotelBooking, HotelCancellationQuote, HotelPromptPayQr, HotelReservation,
};
use crate::services::hotel_client::HotelClient;
use crate::services::notification_service::create_notification;
use crate::utils::mailer::Mailer;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::json;
use sqlx::types::Json;
use sqlx::PgPool;
use uuid::Uuid;

/// Unpaid bookings hold rooms, so one account can only hold a few.
const MAX_UNPAID: i64 = 3;
/// A booking the hotel has not confirmed receiving by now never got there.
const SENDING_LIMIT_MINUTES: i32 = 10;
const SYNC_EVERY: std::time::Duration = std::time::Duration::from_secs(60);
/// In `system_settings`: the newest change seen so far.
const SYNC_CURSOR: &str = "hotel_sync_cursor";
/// BFhotel lists at most this many changes at a time.
const HOTEL_PAGE: usize = 200;

#[derive(sqlx::FromRow)]
struct BookingRow {
    id: Uuid,
    user_id: Uuid,
    status: String,
    check_in_date: NaiveDate,
    check_out_date: NaiveDate,
    reservation: Option<Json<HotelReservation>>,
    created_at: DateTime<Utc>,
}

#[derive(Clone, Copy)]
struct Owner {
    user_id: Uuid,
    booking_id: Uuid,
}

impl From<BookingRow> for HotelBooking {
    fn from(r: BookingRow) -> Self {
        Self {
            id: r.id,
            status: r.status,
            check_in_date: r.check_in_date,
            check_out_date: r.check_out_date,
            reservation: r.reservation.map(|j| j.0),
            created_at: r.created_at,
        }
    }
}

const SELECT: &str = "SELECT id, user_id, status, check_in_date, check_out_date, reservation, created_at FROM hotel_bookings";

/// Someone else's booking looks as if it does not exist.
async fn own(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<BookingRow> {
    let row: Option<BookingRow> =
        sqlx::query_as(&format!("{SELECT} WHERE id = $1 AND user_id = $2"))
            .bind(id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    row.ok_or_else(|| AppError::NotFound("Hotel booking not found".to_string()))
}

async fn own_code(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<String> {
    own(pool, user_id, id)
        .await?
        .reservation
        .map(|r| r.0.confirmation_code)
        .ok_or_else(|| {
            AppError::Conflict("The hotel has not confirmed receiving this booking yet".to_string())
        })
}

pub async fn list(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<HotelBooking>> {
    let rows: Vec<BookingRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE user_id = $1 ORDER BY created_at DESC LIMIT 100"
    ))
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(HotelBooking::from).collect())
}

/// Asks the hotel for the current state, and falls back to the last known one.
pub async fn get(
    pool: &PgPool,
    hotel: &HotelClient,
    mailer: &Mailer,
    user_id: Uuid,
    id: Uuid,
) -> AppResult<HotelBooking> {
    let row = own(pool, user_id, id).await?;
    let Some(Json(known)) = &row.reservation else {
        return Ok(row.into());
    };
    match hotel.reservation(&known.confirmation_code).await {
        Ok(fresh) => {
            save_and_tell(pool, mailer, &fresh).await?;
            Ok(own(pool, user_id, id).await?.into())
        }
        Err(e) => {
            tracing::warn!(error = %e, "Showing the last known state of a hotel booking");
            Ok(row.into())
        }
    }
}

pub async fn book(
    pool: &PgPool,
    hotel: &HotelClient,
    user_id: Uuid,
    req: CreateHotelBookingRequest,
) -> AppResult<HotelBooking> {
    if req.check_out_date <= req.check_in_date {
        return Err(AppError::BadRequest(
            "Check-out must be after check-in".to_string(),
        ));
    }

    let open: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM hotel_bookings WHERE user_id = $1 AND id <> $2 AND status IN ('SENDING', 'PENDING')",
    )
    .bind(user_id)
    .bind(req.id)
    .fetch_one(pool)
    .await?;
    if open >= MAX_UNPAID {
        return Err(AppError::Forbidden(format!(
            "Pay the deposit for one of your {MAX_UNPAID} unpaid hotel bookings, or cancel it, before booking again"
        )));
    }

    // Written before the hotel is asked: if its answer gets lost, the next sync still finds the owner.
    let is_new = sqlx::query(
        r#"
        INSERT INTO hotel_bookings (id, user_id, check_in_date, check_out_date)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (id) DO NOTHING
        "#,
    )
    .bind(req.id)
    .bind(user_id)
    .bind(req.check_in_date)
    .bind(req.check_out_date)
    .execute(pool)
    .await?
    .rows_affected()
        == 1;
    if !is_new {
        let row = own(pool, user_id, req.id).await?;
        if row.reservation.is_some() {
            return Ok(row.into());
        }
        sqlx::query("UPDATE hotel_bookings SET status = 'SENDING', sent_at = NOW(), check_in_date = $2, check_out_date = $3 WHERE id = $1 AND reservation IS NULL")
            .bind(req.id)
            .bind(req.check_in_date)
            .bind(req.check_out_date)
            .execute(pool)
            .await?;
    }

    let mut answer = hotel.book(&req).await;
    if matches!(answer, Err(AppError::Unavailable(_))) {
        answer = hotel.book(&req).await;
    }
    match answer {
        Ok(reservation) => {
            save(pool, &reservation).await?;
            Ok(own(pool, user_id, req.id).await?.into())
        }
        Err(e) => {
            // After a clear no there is nothing to remember. An earlier try may have got through, so its row stays.
            if is_new && !matches!(e, AppError::Unavailable(_)) {
                sqlx::query("DELETE FROM hotel_bookings WHERE id = $1 AND reservation IS NULL")
                    .bind(req.id)
                    .execute(pool)
                    .await?;
            }
            Err(e)
        }
    }
}

pub async fn promptpay_qr(
    pool: &PgPool,
    hotel: &HotelClient,
    user_id: Uuid,
    id: Uuid,
) -> AppResult<HotelPromptPayQr> {
    hotel
        .promptpay_qr(&own_code(pool, user_id, id).await?)
        .await
}

pub async fn send_slip(
    pool: &PgPool,
    hotel: &HotelClient,
    user_id: Uuid,
    id: Uuid,
    amount: f64,
    slip: &str,
) -> AppResult<HotelBooking> {
    let code = own_code(pool, user_id, id).await?;
    save(pool, &hotel.send_slip(&code, amount, slip).await?).await?;
    Ok(own(pool, user_id, id).await?.into())
}

pub async fn cancellation_quote(
    pool: &PgPool,
    hotel: &HotelClient,
    user_id: Uuid,
    id: Uuid,
) -> AppResult<HotelCancellationQuote> {
    hotel
        .cancellation_quote(&own_code(pool, user_id, id).await?)
        .await
}

pub async fn cancel(
    pool: &PgPool,
    hotel: &HotelClient,
    user_id: Uuid,
    id: Uuid,
    req: CancelHotelBookingRequest,
) -> AppResult<HotelBooking> {
    let code = own_code(pool, user_id, id).await?;
    // Saved without a notification: the guest did this
    save(pool, &hotel.cancel(&code, &req).await?).await?;
    Ok(own(pool, user_id, id).await?.into())
}

/// Stores a newer state and returns the one it replaced. An older or unknown one changes nothing.
async fn save(
    pool: &PgPool,
    fresh: &HotelReservation,
) -> AppResult<Option<(Owner, Option<HotelReservation>)>> {
    let Ok(id) = Uuid::parse_str(&fresh.partner_reference) else {
        return Ok(None);
    };
    let mut tx = pool.begin().await?;
    let row: Option<BookingRow> = sqlx::query_as(&format!("{SELECT} WHERE id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let known = row.reservation.map(|j| j.0);
    if known
        .as_ref()
        .is_some_and(|k| k.updated_at > fresh.updated_at || k == fresh)
    {
        return Ok(None);
    }
    sqlx::query(
        "UPDATE hotel_bookings SET status = $2, reservation = $3, check_in_date = $4, check_out_date = $5 WHERE id = $1",
    )
    .bind(id)
    .bind(&fresh.status)
    .bind(Json(fresh))
    .bind(fresh.check_in_date)
    .bind(fresh.check_out_date)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let owner = Owner {
        user_id: row.user_id,
        booking_id: id,
    };
    Ok(Some((owner, known)))
}

/// What the guest should hear about, as a notification kind and an English title.
fn news(
    known: Option<&HotelReservation>,
    fresh: &HotelReservation,
) -> Vec<(&'static str, &'static str)> {
    let payments =
        |r: &HotelReservation, s: &str| r.payments.iter().filter(|p| p.status == s).count();
    let refunds =
        |r: &HotelReservation, s: &str| r.refunds.iter().filter(|p| p.status == s).count();
    let was = known.map_or("SENDING", |k| k.status.as_str());

    let mut news = Vec::new();
    match (was, fresh.status.as_str()) {
        // The answer to the booking request got lost, so the guest was told to wait
        ("SENDING", "PENDING") => news.push((
            "hotel_booking_received",
            "The hotel has your booking. Pay the deposit to keep the room",
        )),
        ("SENDING" | "PENDING", "CONFIRMED") => {
            news.push(("hotel_confirmed", "Your hotel booking is confirmed"))
        }
        (was, "CANCELLED") if was != "CANCELLED" => {
            news.push(("hotel_cancelled", "Your hotel booking was cancelled"))
        }
        _ => {}
    }
    if payments(fresh, "FAILED") > known.map_or(0, |k| payments(k, "FAILED")) {
        news.push((
            "hotel_slip_rejected",
            "The hotel could not accept your payment slip",
        ));
    }
    if refunds(fresh, "COMPLETED") > known.map_or(0, |k| refunds(k, "COMPLETED")) {
        news.push(("hotel_refunded", "The hotel has sent your refund"));
    }
    news
}

/// Stores a newer state and tells the guest what it means for them.
async fn save_and_tell(pool: &PgPool, mailer: &Mailer, fresh: &HotelReservation) -> AppResult<()> {
    let Some((booking, known)) = save(pool, fresh).await? else {
        return Ok(());
    };
    let room = fresh.room_type_name_en.as_ref();
    let body = format!(
        "{} · {} · {} – {}",
        fresh.confirmation_code,
        room.unwrap_or(&fresh.room_type_name),
        fresh.check_in_date,
        fresh.check_out_date
    );
    for (kind, title) in news(known.as_ref(), fresh) {
        tell(pool, mailer, booking, kind, title, &body).await;
    }
    Ok(())
}

async fn tell(pool: &PgPool, mailer: &Mailer, to: Owner, kind: &str, title: &str, body: &str) {
    let link = format!("/hotel-bookings/{}", to.booking_id);
    if let Err(e) = create_notification(pool, to.user_id, kind, title, body, Some(&link)).await {
        tracing::error!(error = %e, "Could not write a hotel notification");
    }
    let email: Result<String, _> = sqlx::query_scalar("SELECT email FROM users WHERE id = $1")
        .bind(to.user_id)
        .fetch_one(pool)
        .await;
    if let Ok(email) = email {
        let (mailer, subject, body) = (
            mailer.clone(),
            format!("BF-property: {title}"),
            body.to_string(),
        );
        tokio::spawn(async move { mailer.send_email(&email, &subject, &body).await });
    }
}

/// Fetches what changed at the hotel since the last time and tells the guests.
pub async fn sync(pool: &PgPool, hotel: &HotelClient, mailer: &Mailer) -> AppResult<()> {
    let first: Option<DateTime<Utc>> =
        sqlx::query_scalar("SELECT MIN(created_at) FROM hotel_bookings")
            .fetch_one(pool)
            .await?;
    // Without bookings there is nothing to ask for
    let Some(first) = first else { return Ok(()) };
    let saved: Option<Json<DateTime<Utc>>> =
        sqlx::query_scalar("SELECT value FROM system_settings WHERE key = $1")
            .bind(SYNC_CURSOR)
            .fetch_optional(pool)
            .await?;
    // The overlap covers changes that were still being written during the last sync
    let mut since = match &saved {
        Some(newest) => newest.0 - Duration::minutes(2),
        None => first - Duration::days(1),
    };

    loop {
        let changes = hotel.changes(since).await?;
        for fresh in &changes {
            save_and_tell(pool, mailer, fresh).await?;
        }
        let Some(newest) = changes.last().map(|c| c.updated_at) else {
            break;
        };
        let moved = newest > since;
        since = newest;
        if changes.len() < HOTEL_PAGE || !moved {
            sqlx::query(
                r#"
                INSERT INTO system_settings (key, value) VALUES ($1, $2)
                ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value
                "#,
            )
            .bind(SYNC_CURSOR)
            .bind(json!(newest))
            .execute(pool)
            .await?;
            break;
        }
    }

    let lost: Vec<BookingRow> = sqlx::query_as(
        r#"
        UPDATE hotel_bookings SET status = 'FAILED'
        WHERE status = 'SENDING' AND sent_at < NOW() - make_interval(mins => $1)
        RETURNING id, user_id, status, check_in_date, check_out_date, reservation, created_at
        "#,
    )
    .bind(SENDING_LIMIT_MINUTES)
    .fetch_all(pool)
    .await?;
    for b in lost {
        let to = Owner {
            user_id: b.user_id,
            booking_id: b.id,
        };
        let body = format!("{} – {}", b.check_in_date, b.check_out_date);
        let title = "The hotel did not receive your booking, please book again";
        tell(pool, mailer, to, "hotel_booking_failed", title, &body).await;
    }
    Ok(())
}

pub fn start_sync(pool: PgPool, hotel: HotelClient, mailer: Mailer) {
    if !hotel.is_enabled() {
        return;
    }
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(SYNC_EVERY);
        timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            timer.tick().await;
            if let Err(e) = sync(&pool, &hotel, &mailer).await {
                tracing::warn!(error = %e, "Could not update hotel bookings, trying again in a minute");
            }
        }
    });
}
