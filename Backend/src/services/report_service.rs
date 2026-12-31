use crate::dto::report::CreatePropertyReportRequest;
use crate::error::{AppError, AppResult};
use crate::models::report::PropertyReport;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_report(
    pool: &PgPool,
    property_id: Uuid,
    reporter_user_id: Option<Uuid>,
    reporter_email_fallback: Option<&str>,
    req: CreatePropertyReportRequest,
) -> AppResult<PropertyReport> {
    let prop: Option<(bool,)> = sqlx::query_as("SELECT is_public FROM properties WHERE id = $1")
        .bind(property_id)
        .fetch_optional(pool)
        .await?;
    let Some((is_public,)) = prop else {
        return Err(AppError::NotFound("Property not found".to_string()));
    };
    // Avoid disclosing existence of private/hidden listings.
    if !is_public {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    if let Some(uid) = reporter_user_id {
        let dup: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM property_reports WHERE property_id = $1 AND reporter_user_id = $2 AND status = 'open'",
        )
        .bind(property_id)
        .bind(uid)
        .fetch_optional(pool)
        .await?;
        if dup.is_some() {
            return Err(AppError::Conflict(
                "You already have an open report for this listing".to_string(),
            ));
        }
    }

    let email = req
        .reporter_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(reporter_email_fallback)
        .map(str::to_string);

    let report: PropertyReport = sqlx::query_as(
        r#"
        INSERT INTO property_reports (property_id, reporter_user_id, reporter_email, reason, details)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, property_id, reporter_user_id, reporter_email, reason, details, status, admin_note, created_at, updated_at
        "#,
    )
    .bind(property_id)
    .bind(reporter_user_id)
    .bind(email)
    .bind(req.reason.trim())
    .bind(req.details.unwrap_or_default().trim())
    .fetch_one(pool)
    .await?;

    Ok(report)
}
