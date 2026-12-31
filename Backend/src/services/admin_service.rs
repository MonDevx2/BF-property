use crate::config::Config;
use crate::dto::admin::{
    AdminListQuery, AdminOverviewResponse, AdminPropertyItem, AdminUserItem,
    UpdateSystemSettingsRequest,
};
use crate::dto::common::{AnnouncementDto, PaginatedResponse, SystemStatusResponse};
use crate::dto::report::UpdateReportStatusRequest;
use crate::error::{AppError, AppResult};
use crate::models::role;
use crate::models::report::{AdminReportItem, PropertyReport};
use crate::services::audit_service::{self, SecurityAuditLog};
use crate::services::notice::Notice;
use crate::services::property_service::escape_like_pattern;
use crate::services::{notification_service, property_service, review_service};
use serde_json::json;
use sqlx::{PgPool, Postgres, QueryBuilder};
use std::path::Path;
use uuid::Uuid;

pub async fn get_overview(pool: &PgPool) -> AppResult<AdminOverviewResponse> {
    let total_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE deleted_at IS NULL")
        .fetch_one(pool)
        .await?;
    let verified_users: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE email_verified_at IS NOT NULL")
            .fetch_one(pool)
            .await?;
    let total_properties: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM properties")
        .fetch_one(pool)
        .await?;
    let sale_properties: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM properties WHERE listing_intent = 'sale'")
            .fetch_one(pool)
            .await?;
    let rent_properties: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM properties WHERE listing_intent = 'rent'")
            .fetch_one(pool)
            .await?;
    let verified_properties: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM properties WHERE is_verified = TRUE")
            .fetch_one(pool)
            .await?;
    let open_reports: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM property_reports WHERE status = 'open'")
            .fetch_one(pool)
            .await?;
    let total_inquiries: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM contact_inquiries")
        .fetch_one(pool)
        .await?;
    let pending_appointments: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM contact_inquiries WHERE appointment_status = 'pending' AND preferred_date IS NOT NULL",
    )
    .fetch_one(pool)
    .await?;

    let pending_reviews: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM properties WHERE review_status = 'pending' AND status <> 4",
    )
    .fetch_one(pool)
    .await?;
    let pending_boosts: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM boost_orders WHERE status = 'checking'")
            .fetch_one(pool)
            .await?;
    let pending_applications: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM role_applications WHERE status = 'pending'")
            .fetch_one(pool)
            .await?;

    Ok(AdminOverviewResponse {
        total_users,
        verified_users,
        total_properties,
        sale_properties,
        rent_properties,
        verified_properties,
        open_reports,
        total_inquiries,
        pending_appointments,
        pending_reviews,
        pending_applications,
        pending_boosts,
    })
}

pub async fn list_users(
    pool: &PgPool,
    query: AdminListQuery,
) -> AppResult<PaginatedResponse<AdminUserItem>> {
    let page = query.page.unwrap_or(1).clamp(1, 1000);
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = ((page - 1) as i64) * (limit as i64);

    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM users u WHERE u.deleted_at IS NULL");
    if let Some(s) = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let p = escape_like_pattern(s);
        count_qb.push(" AND (u.email ILIKE ");
        count_qb.push_bind(p.clone());
        count_qb.push(" ESCAPE '\\' OR u.display_name ILIKE ");
        count_qb.push_bind(p);
        count_qb.push(" ESCAPE '\\')");
    }
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut qb = QueryBuilder::<Postgres>::new(
        r#"
        SELECT u.id, u.email, u.display_name, u.phone, u.role, u.is_verified_agent,
               u.email_verified_at, u.last_sign_in_at, u.created_at, u.suspended_until,
               u.suspension_reason, u.license_no, u.hrm_employee_id IS NOT NULL AS is_hrm,
               COALESCE((SELECT COUNT(*) FROM properties p WHERE p.owner_id = u.id), 0) AS listing_count
        FROM users u
        WHERE u.deleted_at IS NULL
        "#,
    );
    if let Some(s) = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let p = escape_like_pattern(s);
        qb.push(" AND (u.email ILIKE ");
        qb.push_bind(p.clone());
        qb.push(" ESCAPE '\\' OR u.display_name ILIKE ");
        qb.push_bind(p);
        qb.push(" ESCAPE '\\')");
    }
    qb.push(" ORDER BY u.created_at DESC LIMIT ");
    qb.push_bind(limit as i64);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let items: Vec<AdminUserItem> = qb.build_query_as().fetch_all(pool).await?;
    Ok(PaginatedResponse::new(items, page, limit, total))
}

fn review_filter(query: &AdminListQuery) -> Option<&'static str> {
    match query.status.as_deref().map(str::trim) {
        Some("pending") => Some("pending"),
        Some("approved") => Some("approved"),
        Some("rejected") => Some("rejected"),
        _ => None,
    }
}

pub async fn list_properties(
    pool: &PgPool,
    query: AdminListQuery,
) -> AppResult<PaginatedResponse<AdminPropertyItem>> {
    let page = query.page.unwrap_or(1).clamp(1, 1000);
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = ((page - 1) as i64) * (limit as i64);

    let mut count_qb = QueryBuilder::<Postgres>::new(
        "SELECT COUNT(*) FROM properties p JOIN users u ON u.id = p.owner_id WHERE u.deleted_at IS NULL",
    );
    if let Some(s) = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let p = escape_like_pattern(s);
        count_qb.push(" AND (p.name ILIKE ");
        count_qb.push_bind(p.clone());
        count_qb.push(" ESCAPE '\\' OR p.province ILIKE ");
        count_qb.push_bind(p.clone());
        count_qb.push(" ESCAPE '\\' OR u.email ILIKE ");
        count_qb.push_bind(p);
        count_qb.push(" ESCAPE '\\')");
    }
    if let Some(st) = review_filter(&query) {
        // A private listing is not up for review until its owner makes it public
        count_qb.push(" AND p.status <> 4 AND p.review_status = ");
        count_qb.push_bind(st);
    }
    if let Some(v) = query.verified {
        count_qb.push(" AND p.is_verified = ");
        count_qb.push_bind(v);
    }
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut qb = QueryBuilder::<Postgres>::new(
        r#"
        SELECT p.id, p.slug, p.name, p.property_type, p.listing_intent, p.status,
               p.price, p.province, p.is_verified, p.is_featured, p.view_count,
               p.review_status, p.review_note, p.submitted_at,
               (u.suspended_until IS NOT NULL AND u.suspended_until > NOW()) AS owner_suspended,
               (u.email_verified_at IS NOT NULL) AS owner_email_verified, u.role AS owner_role,
               u.display_name AS owner_name, u.email AS owner_email,
               COALESCE((SELECT COUNT(*) FROM property_reports r WHERE r.property_id = p.id AND r.status = 'open'), 0) AS open_reports,
               p.created_at
        FROM properties p
        JOIN users u ON u.id = p.owner_id
        WHERE u.deleted_at IS NULL
        "#,
    );
    if let Some(s) = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let p = escape_like_pattern(s);
        qb.push(" AND (p.name ILIKE ");
        qb.push_bind(p.clone());
        qb.push(" ESCAPE '\\' OR p.province ILIKE ");
        qb.push_bind(p.clone());
        qb.push(" ESCAPE '\\' OR u.email ILIKE ");
        qb.push_bind(p);
        qb.push(" ESCAPE '\\')");
    }
    if let Some(st) = review_filter(&query) {
        // A private listing is not up for review until its owner makes it public
        qb.push(" AND p.status <> 4 AND p.review_status = ");
        qb.push_bind(st);
    }
    if let Some(v) = query.verified {
        qb.push(" AND p.is_verified = ");
        qb.push_bind(v);
    }
    // The queue is first come, first served
    qb.push(if review_filter(&query) == Some("pending") {
        " ORDER BY p.submitted_at ASC LIMIT "
    } else {
        " ORDER BY p.created_at DESC LIMIT "
    });
    qb.push_bind(limit as i64);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let items: Vec<AdminPropertyItem> = qb.build_query_as().fetch_all(pool).await?;
    Ok(PaginatedResponse::new(items, page, limit, total))
}

pub async fn fetch_property_item(pool: &PgPool, id: Uuid) -> AppResult<AdminPropertyItem> {
    let item: AdminPropertyItem = sqlx::query_as(
        r#"
        SELECT p.id, p.slug, p.name, p.property_type, p.listing_intent, p.status,
               p.price, p.province, p.is_verified, p.is_featured, p.view_count,
               p.review_status, p.review_note, p.submitted_at,
               (u.suspended_until IS NOT NULL AND u.suspended_until > NOW()) AS owner_suspended,
               (u.email_verified_at IS NOT NULL) AS owner_email_verified, u.role AS owner_role,
               u.display_name AS owner_name, u.email AS owner_email,
               COALESCE((SELECT COUNT(*) FROM property_reports r WHERE r.property_id = p.id AND r.status = 'open'), 0) AS open_reports,
               p.created_at
        FROM properties p
        JOIN users u ON u.id = p.owner_id
        WHERE p.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(item)
}

pub async fn set_property_verified(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    actor_role: &str,
    property_id: Uuid,
    is_verified: bool,
) -> AppResult<AdminPropertyItem> {
    if is_verified {
        review_service::ensure_not_own_listing(pool, property_id, admin_id, actor_role).await?;
    }
    let updated: Option<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "UPDATE properties SET is_verified = $1 WHERE id = $2 RETURNING id, owner_id, name, slug",
    )
    .bind(is_verified)
    .bind(property_id)
    .fetch_optional(pool)
    .await?;

    let (id, owner_id, name, slug) =
        updated.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;

    if is_verified {
        let notice = Notice::ListingVerified {
            listing: &name,
            slug: &slug,
        };
        notification_service::notify_or_log(pool, owner_id, &notice).await;
    }

    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_property_verify_toggled",
        Some("property"),
        Some(&property_id.to_string()),
        json!({ "is_verified": is_verified, "slug": slug }),
    )
    .await;

    fetch_property_item(pool, id).await
}

pub async fn set_property_featured(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    property_id: Uuid,
    is_featured: bool,
    days: Option<i64>,
) -> AppResult<AdminPropertyItem> {
    let until = if is_featured {
        Some(chrono::Utc::now() + chrono::Duration::days(days.unwrap_or(30).clamp(1, 365)))
    } else {
        None
    };
    let updated: Option<(Uuid, String)> = sqlx::query_as(
        "UPDATE properties SET is_featured = $1, featured_until = $2 WHERE id = $3 RETURNING id, slug",
    )
    .bind(is_featured)
    .bind(until)
    .bind(property_id)
    .fetch_optional(pool)
    .await?;

    let (id, slug) = updated.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;

    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_property_featured_toggled",
        Some("property"),
        Some(&property_id.to_string()),
        json!({ "is_featured": is_featured, "slug": slug }),
    )
    .await;

    fetch_property_item(pool, id).await
}

pub async fn force_delete_property(
    pool: &PgPool,
    upload_dir: &Path,
    admin_id: Uuid,
    admin_email: &str,
    property_id: Uuid,
) -> AppResult<()> {
    property_service::force_delete_property(pool, upload_dir, property_id).await?;
    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_property_deleted",
        Some("property"),
        Some(&property_id.to_string()),
        json!({}),
    )
    .await;
    Ok(())
}

pub async fn list_reports(pool: &PgPool, status: Option<&str>) -> AppResult<Vec<AdminReportItem>> {
    let mut qb = QueryBuilder::<Postgres>::new(
        r#"
        SELECT r.id, r.property_id, p.name AS property_name, p.slug AS property_slug,
               p.contact_email AS owner_email, r.reporter_user_id, r.reporter_email,
               r.reason, r.details, r.status, r.admin_note, r.created_at, r.updated_at
        FROM property_reports r
        JOIN properties p ON p.id = r.property_id
        WHERE 1=1
        "#,
    );
    if let Some(st) = status
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| matches!(s.as_str(), "open" | "reviewed" | "resolved" | "dismissed"))
    {
        qb.push(" AND r.status = ");
        qb.push_bind(st);
    }
    qb.push(" ORDER BY r.created_at DESC LIMIT 100");
    let items: Vec<AdminReportItem> = qb.build_query_as().fetch_all(pool).await?;
    Ok(items)
}

pub async fn update_report_status(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    actor_role: &str,
    report_id: Uuid,
    req: UpdateReportStatusRequest,
) -> AppResult<PropertyReport> {
    let normalized = req.status.trim().to_ascii_lowercase();
    if !matches!(
        normalized.as_str(),
        "open" | "reviewed" | "resolved" | "dismissed"
    ) {
        return Err(AppError::Validation(
            "status must be open, reviewed, resolved, or dismissed".to_string(),
            None,
        ));
    }

    let own_listing: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM property_reports r JOIN properties p ON p.id = r.property_id WHERE r.id = $1 AND p.owner_id = $2)",
    )
    .bind(report_id)
    .bind(admin_id)
    .fetch_one(pool)
    .await?;
    if own_listing && actor_role != role::ADMIN {
        return Err(AppError::Forbidden(
            "Someone else has to handle a report about your own listing".to_string(),
        ));
    }

    let report: PropertyReport = sqlx::query_as(
        r#"
        UPDATE property_reports
        SET status = $1, admin_note = $2
        WHERE id = $3
        RETURNING id, property_id, reporter_user_id, reporter_email, reason, details, status, admin_note, created_at, updated_at
        "#,
    )
    .bind(&normalized)
    .bind(req.admin_note.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(report_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Report not found".to_string()))?;

    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_report_updated",
        Some("report"),
        Some(&report_id.to_string()),
        json!({ "status": normalized }),
    )
    .await;

    Ok(report)
}

pub async fn update_system_settings(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    req: UpdateSystemSettingsRequest,
    config: &Config,
) -> AppResult<SystemStatusResponse> {
    let cleaned_text = req
        .announcement_text
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    sqlx::query(
        r#"
        INSERT INTO system_settings (key, value) VALUES ('maintenance', $1)
        ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value
        "#,
    )
    .bind(json!(req.maintenance))
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO system_settings (key, value) VALUES ('announcement', $1)
        ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value
        "#,
    )
    .bind(json!({
        "active": req.announcement_active,
        "text": cleaned_text
    }))
    .execute(pool)
    .await?;

    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_system_settings_updated",
        Some("system"),
        Some("settings"),
        json!({
            "maintenance": req.maintenance,
            "announcement_active": req.announcement_active
        }),
    )
    .await;

    Ok(SystemStatusResponse {
        maintenance: req.maintenance,
        announcement: AnnouncementDto {
            active: req.announcement_active,
            text: cleaned_text,
        },
        hotels_enabled: config.hotels_enabled(),
        boost_price: config.boost_sale.as_ref().map(|s| s.price),
    })
}

pub async fn list_audit_logs(pool: &PgPool, limit: u32) -> AppResult<Vec<SecurityAuditLog>> {
    let lim = limit.clamp(1, 200) as i64;
    let items: Vec<SecurityAuditLog> = sqlx::query_as(
        r#"
        SELECT id, actor_user_id, actor_email, action, target_type, target_id, metadata, created_at
        FROM security_audit_logs
        ORDER BY created_at DESC
        LIMIT $1
        "#,
    )
    .bind(lim)
    .fetch_all(pool)
    .await?;
    Ok(items)
}
