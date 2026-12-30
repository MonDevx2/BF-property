use crate::dto::common::ApiResponse;
use crate::dto::inquiry::SubscribeRequest;
use crate::error::{AppError, AppResult};
use crate::models::inquiry::Subscription;
use crate::services::inquiry_service;
use crate::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use validator::Validate;

#[utoipa::path(
    post,
    path = "/api/v1/subscriptions",
    tag = "Subscriptions",
    request_body = SubscribeRequest,
    responses((status = 201, description = "Subscribed to newsletter", body = ApiResponse<Subscription>))
)]
pub async fn subscribe(
    State(state): State<AppState>,
    Json(req): Json<SubscribeRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<Subscription>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let sub = inquiry_service::subscribe_email(&state.pool, &req.email).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(sub))))
}
