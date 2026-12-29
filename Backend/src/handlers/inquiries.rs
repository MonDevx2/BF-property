use crate::dto::common::ApiResponse;
use crate::dto::inquiry::CreateInquiryRequest;
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::inquiry::ContactInquiry;
use crate::services::inquiry_service;
use crate::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    post,
    path = "/api/v1/properties/{id}/inquiries",
    tag = "Inquiries",
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = CreateInquiryRequest,
    responses((status = 201, description = "Inquiry submitted", body = ApiResponse<ContactInquiry>))
)]
pub async fn create_inquiry(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateInquiryRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<ContactInquiry>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let inquiry = inquiry_service::create_inquiry(&state.pool, &state.mailer, id, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(inquiry))))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/{id}/inquiries",
    tag = "Inquiries",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    responses(
        (status = 200, description = "Property inquiries", body = ApiResponse<Vec<ContactInquiry>>),
        (status = 403, description = "Not property owner")
    )
)]
pub async fn list_inquiries(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<Vec<ContactInquiry>>>> {
    let items = inquiry_service::list_property_inquiries(&state.pool, id, user.id).await?;
    Ok(Json(ApiResponse::new(items)))
}
