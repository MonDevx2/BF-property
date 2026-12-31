//! Paid boosts. No bank tells us about a payment, so an admin compares each slip with the account.

use crate::config::BoostSale;
use crate::dto::boost::{AdminBoostOrder, BoostOrder, BoostPayment, DecideBoostOrderRequest};
use crate::error::{AppError, AppResult};
use crate::services::audit_service;
use crate::services::notice::Notice;
use crate::services::notification_service::notify_or_log;
use crate::services::property_service::ensure_owner;
use crate::utils::jwt::hash_token;
use crate::utils::mailer::Mailer;
use crate::utils::promptpay;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

pub const DAYS: i16 = 7;

const COLUMNS: &str = "id, property_id, listing_name, amount, days, status, note, slip_at, created_at";

fn with_qr(order: BoostOrder, sale: &BoostSale) -> AppResult<BoostPayment> {
    let qr_payload = promptpay::payload(&sale.promptpay_id, i64::from(order.amount))
        .ok_or_else(|| AppError::Internal("BOOST_PROMPTPAY_ID is not valid".to_string()))?;
    Ok(BoostPayment {
        order,
        promptpay_id: sale.promptpay_id.clone(),
        qr_payload,
    })
}

/// Opens the order of a listing, or the one that is still open at the price it started with.
pub async fn order(
    pool: &PgPool,
    sale: &BoostSale,
    property_id: Uuid,
    owner_id: Uuid,
) -> AppResult<BoostPayment> {
    let listing = ensure_owner(pool, property_id, owner_id).await?;
    if !matches!(listing.status, 1 | 2) || listing.review_status != "approved" {
        return Err(AppError::BadRequest(
            "Only published listings can be featured".to_string(),
        ));
    }
    // Two presses at the same moment both read the one row that got in
    sqlx::query(
        "INSERT INTO boost_orders (property_id, owner_id, listing_name, amount, days) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (property_id) WHERE status IN ('waiting', 'checking', 'rejected') DO NOTHING",
    )
    .bind(property_id)
    .bind(owner_id)
    .bind(&listing.name)
    .bind(sale.price)
    .bind(DAYS)
    .execute(pool)
    .await?;
    let order: BoostOrder = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM boost_orders WHERE property_id = $1 AND status IN ('waiting', 'checking', 'rejected')"
    ))
    .bind(property_id)
    .fetch_one(pool)
    .await?;
    with_qr(order, sale)
}

pub async fn mine(pool: &PgPool, owner_id: Uuid) -> AppResult<Vec<BoostOrder>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM boost_orders WHERE owner_id = $1 ORDER BY created_at DESC LIMIT 100"
    ))
    .bind(owner_id)
    .fetch_all(pool)
    .await?)
}

/// `slip` is the photo as a data URL, already checked and shrunk
pub async fn send_slip(
    pool: &PgPool,
    id: Uuid,
    owner_id: Uuid,
    slip: &str,
) -> AppResult<BoostOrder> {
    let hash = hash_token(slip);
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM boost_orders WHERE slip_hash = $1 AND id <> $2 AND status IN ('checking', 'paid'))",
    )
    .bind(&hash)
    .bind(id)
    .fetch_one(pool)
    .await?;
    if used {
        return Err(AppError::Conflict(
            "This slip was already used for another boost".to_string(),
        ));
    }
    let order: BoostOrder = sqlx::query_as(&format!(
        "UPDATE boost_orders SET slip = $3, slip_hash = $4, slip_at = NOW(), status = 'checking', note = NULL
         WHERE id = $1 AND owner_id = $2 AND status IN ('waiting', 'rejected') RETURNING {COLUMNS}"
    ))
    .bind(id)
    .bind(owner_id)
    .bind(slip)
    .bind(&hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("No boost is waiting for a slip here".to_string()))?;

    let admins: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE role = 'admin'")
        .fetch_all(pool)
        .await?;
    let notice = Notice::BoostSlip { listing: &order.listing_name };
    for admin in admins {
        notify_or_log(pool, admin, &notice).await;
    }
    Ok(order)
}

pub async fn cancel(pool: &PgPool, id: Uuid, owner_id: Uuid) -> AppResult<()> {
    let done = sqlx::query(
        "UPDATE boost_orders SET status = 'cancelled', slip = NULL
         WHERE id = $1 AND owner_id = $2 AND status IN ('waiting', 'rejected')",
    )
    .bind(id)
    .bind(owner_id)
    .execute(pool)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound("This boost cannot be cancelled".to_string()));
    }
    Ok(())
}

/// The slips to check first, then the latest decisions
pub async fn list_for_admin(pool: &PgPool) -> AppResult<Vec<AdminBoostOrder>> {
    Ok(sqlx::query_as(
        r#"
        SELECT o.id, o.listing_name, p.slug AS listing_slug, u.display_name AS owner_name, u.email AS owner_email,
               o.amount, o.days, o.status, o.note, o.slip, o.slip_at, o.decided_at, o.created_at
        FROM boost_orders o
        LEFT JOIN properties p ON p.id = o.property_id
        LEFT JOIN users u ON u.id = o.owner_id
        WHERE o.slip IS NOT NULL
        ORDER BY o.status = 'checking' DESC, CASE WHEN o.status = 'checking' THEN o.slip_at END ASC, o.slip_at DESC
        LIMIT 50
        "#,
    )
    .fetch_all(pool)
    .await?)
}

#[derive(sqlx::FromRow)]
struct Decided {
    owner_id: Option<Uuid>,
    property_id: Option<Uuid>,
    listing_name: String,
    amount: i32,
    days: i16,
}

pub async fn decide(
    pool: &PgPool,
    mailer: &Mailer,
    admin_id: Uuid,
    admin_email: &str,
    id: Uuid,
    req: DecideBoostOrderRequest,
) -> AppResult<()> {
    let note = req.note.as_deref().map(str::trim).filter(|n| !n.is_empty());
    if !req.approve && note.is_none() {
        return Err(AppError::Validation(
            "Say why the slip is turned down".to_string(),
            None,
        ));
    }
    let mut tx = pool.begin().await?;
    let order: Option<Decided> = sqlx::query_as(
        "UPDATE boost_orders SET status = $2, note = $3, decided_by = $4, decided_at = NOW()
         WHERE id = $1 AND status = 'checking'
         RETURNING owner_id, property_id, listing_name, amount, days",
    )
    .bind(id)
    .bind(if req.approve { "paid" } else { "rejected" })
    .bind(note)
    .bind(admin_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Decided { owner_id, property_id, listing_name: listing, amount, days } = order
        .ok_or_else(|| AppError::Conflict("Someone else already decided on this slip".to_string()))?;
    if req.approve {
        // Added to the days that are left. A listing featured without an end keeps it that way.
        sqlx::query(
            r#"
            UPDATE properties SET is_featured = TRUE, featured_until = CASE
                WHEN is_featured AND featured_until IS NULL THEN NULL
                ELSE GREATEST(COALESCE(featured_until, NOW()), NOW()) + make_interval(days => $2)
            END
            WHERE id = $1
            "#,
        )
        .bind(property_id)
        .bind(i32::from(days))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        if req.approve { "boost_paid" } else { "boost_rejected" },
        Some("boost_order"),
        Some(&id.to_string()),
        json!({ "amount": amount, "days": days }),
    )
    .await;
    if let Some(owner_id) = owner_id {
        let notice = match note {
            Some(note) if !req.approve => Notice::BoostRejected { listing: &listing, note },
            _ => Notice::BoostStarted { listing: &listing, days },
        };
        if let Some(reader) = notify_or_log(pool, owner_id, &notice).await {
            mailer.send_notice(&reader.email, reader.lang(), &notice);
        }
    }
    Ok(())
}
