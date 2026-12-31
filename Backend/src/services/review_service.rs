use crate::dto::admin::{
    AdminPropertyItem, AdminUserItem, ReviewPropertyRequest, SuspendUserRequest,
};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::property::PropertyDto;
use crate::models::role;
use crate::services::{
    admin_service, audit_service, notification_service, property_service, role_service,
};
use crate::utils::mailer::Mailer;
use chrono::{Duration, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const MODERATOR_MAX_SUSPENSION_DAYS: i64 = 30;

/// A moderator never decides on a listing of their own. Admins may.
pub async fn ensure_not_own_listing(
    pool: &PgPool,
    property_id: Uuid,
    actor_id: Uuid,
    actor_role: &str,
) -> AppResult<()> {
    let owner: Option<Uuid> = sqlx::query_scalar("SELECT owner_id FROM properties WHERE id = $1")
        .bind(property_id)
        .fetch_optional(pool)
        .await?;
    let owner = owner.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if owner == actor_id && actor_role != role::ADMIN {
        return Err(AppError::Forbidden(
            "Someone else has to review your own listing".to_string(),
        ));
    }
    Ok(())
}

pub async fn review_listing(
    pool: &PgPool,
    mailer: &Mailer,
    actor: &AuthUser,
    property_id: Uuid,
    req: ReviewPropertyRequest,
) -> AppResult<AdminPropertyItem> {
    ensure_not_own_listing(pool, property_id, actor.id, &actor.role).await?;
    let note = req
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if !req.approve && note.is_none() {
        return Err(AppError::Validation(
            "Tell the owner what to fix".to_string(),
            None,
        ));
    }
    if req.approve && req.submitted_at.is_none() {
        return Err(AppError::Validation(
            "submitted_at is required to approve a listing".to_string(),
            None,
        ));
    }

    // Approving needs the version that was read. Taking a listing down works on any version.
    let updated: Option<(Uuid, String, String)> = sqlx::query_as(
        r#"
        UPDATE properties p
        SET review_status = CASE WHEN $2 THEN 'approved' ELSE 'rejected' END,
            review_note = CASE WHEN $2 THEN NULL ELSE $3 END,
            is_verified = p.is_verified AND $2,
            reviewed_by = $4, reviewed_at = NOW()
        FROM users u
        WHERE p.id = $1 AND u.id = p.owner_id AND p.status <> 4
          AND (NOT $2 OR (p.submitted_at = $5
                          AND (u.suspended_until IS NULL OR u.suspended_until <= NOW())))
        RETURNING p.owner_id, p.name, p.slug
        "#,
    )
    .bind(property_id)
    .bind(req.approve)
    .bind(&note)
    .bind(actor.id)
    .bind(req.submitted_at)
    .fetch_optional(pool)
    .await?;
    let Some((owner_id, name, slug)) = updated else {
        return Err(AppError::Conflict(
            "The listing changed, became private, or its owner is suspended. Open it again."
                .to_string(),
        ));
    };

    let (kind, title, body, link) = if req.approve {
        (
            "listing_approved",
            format!("Listing published: {name}"),
            "Your listing passed the review and is now public.".to_string(),
            format!("/properties/{slug}"),
        )
    } else {
        (
            "listing_rejected",
            format!("Listing needs changes: {name}"),
            note.clone().unwrap_or_default(),
            format!("/listings/{property_id}/edit"),
        )
    };
    let _ =
        notification_service::create_notification(pool, owner_id, kind, &title, &body, Some(&link))
            .await;

    audit_service::log_security_event(
        pool,
        Some(actor.id),
        Some(&actor.email),
        "listing_reviewed",
        Some("property"),
        Some(&property_id.to_string()),
        json!({ "approved": req.approve, "note": note, "slug": slug }),
    )
    .await;

    if req.approve {
        let row = property_service::fetch_by_id_raw(pool, property_id, None).await?;
        property_service::announce_once_public(pool, mailer, &PropertyDto::from(row)).await;
    }
    admin_service::fetch_property_item(pool, property_id).await
}

pub async fn suspend_user(
    pool: &PgPool,
    actor: &AuthUser,
    target_id: Uuid,
    req: SuspendUserRequest,
) -> AppResult<AdminUserItem> {
    let is_admin = actor.role == role::ADMIN;
    if actor.id == target_id {
        return Err(AppError::BadRequest(
            "You cannot suspend your own account".to_string(),
        ));
    }
    if !is_admin && req.days > MODERATOR_MAX_SUSPENSION_DAYS {
        return Err(AppError::Forbidden(format!(
            "Moderators can suspend an account for up to {MODERATOR_MAX_SUSPENSION_DAYS} days"
        )));
    }
    let reason = req
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if req.days > 0 && reason.is_none() {
        return Err(AppError::Validation(
            "A reason is required to suspend an account".to_string(),
            None,
        ));
    }

    let mut tx = pool.begin().await?;
    let current: Option<(String, Option<chrono::DateTime<Utc>>)> =
        sqlx::query_as("SELECT role, suspended_until FROM users WHERE id = $1 FOR UPDATE")
            .bind(target_id)
            .fetch_optional(&mut *tx)
            .await?;
    let (target_role, current_until) =
        current.ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
    if !is_admin {
        if role::is_staff(&target_role) {
            return Err(AppError::Forbidden(
                "Only an admin can suspend a staff account".to_string(),
            ));
        }
        // A longer suspension came from an admin, so only an admin shortens it
        let max = Utc::now() + Duration::days(MODERATOR_MAX_SUSPENSION_DAYS);
        if current_until.is_some_and(|until| until > max) {
            return Err(AppError::Forbidden(
                "Only an admin can change this suspension".to_string(),
            ));
        }
    }

    if req.days > 0 {
        sqlx::query(
            r#"
            UPDATE users SET suspended_until = $1, suspension_reason = $2,
                             token_version = token_version + 1
            WHERE id = $3
            "#,
        )
        .bind(Utc::now() + Duration::days(req.days))
        .bind(&reason)
        .bind(target_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(target_id)
        .execute(&mut *tx)
        .await?;
        // Their listings leave the site now and are read again before they return
        sqlx::query(
            r#"
            UPDATE properties SET review_status = 'pending', submitted_at = NOW()
            WHERE owner_id = $1 AND review_status = 'approved'
            "#,
        )
        .bind(target_id)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE users SET suspended_until = NULL, suspension_reason = NULL WHERE id = $1",
        )
        .bind(target_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    audit_service::log_security_event(
        pool,
        Some(actor.id),
        Some(&actor.email),
        if req.days > 0 { "user_suspended" } else { "user_suspension_lifted" },
        Some("user"),
        Some(&target_id.to_string()),
        json!({ "days": req.days, "reason": reason }),
    )
    .await;

    role_service::fetch_user_item(pool, target_id).await
}
