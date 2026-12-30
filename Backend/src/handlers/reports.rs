use crate::dto::common::ApiResponse;
use crate::dto::report::CreatePropertyReportRequest;
use crate::error::{AppError, AppResult};
use crate::middleware::auth::OptionalAuthUser;
use crate::models::report::PropertyReport;
use crate::services::report_service;
use crate::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    post,
    path = "/api/v1/properties/{id}/report",
    tag = "Reports",
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = CreatePropertyReportRequest,
    responses((status = 201, description = "Report submitted", body = ApiResponse<PropertyReport>))
)]
pub async fn report_property(
    State(state): State<AppState>,
    OptionalAuthUser(reporter): OptionalAuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreatePropertyReportRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<PropertyReport>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let (reporter_id, reporter_email) = match reporter {
        Some(u) => (Some(u.id), Some(u.email)),
        None => (None, None),
    };
    let report = report_service::create_report(
        &state.pool,
        id,
        reporter_id,
        reporter_email.as_deref(),
        req,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(report))))
}
