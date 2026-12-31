use crate::dto::common::{ApiResponse, MessageResponse};
use crate::dto::inquiry::{NewsletterLinkRequest, SubscribeRequest};
use crate::error::{AppError, AppResult};
use crate::models::inquiry::Subscription;
use crate::services::newsletter_service;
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
    responses((status = 201, description = "A mail asks the reader to confirm", body = ApiResponse<Subscription>))
)]
pub async fn subscribe(
    State(state): State<AppState>,
    Json(req): Json<SubscribeRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<Subscription>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let locale = req.locale.as_deref().unwrap_or("th");
    let sub =
        newsletter_service::subscribe(&state.pool, &state.config, &state.mailer, &req.email, locale)
            .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(sub))))
}

#[utoipa::path(
    post,
    path = "/api/v1/subscriptions/confirm",
    tag = "Subscriptions",
    request_body = NewsletterLinkRequest,
    responses((status = 200, description = "Newsletter confirmed", body = ApiResponse<MessageResponse>))
)]
pub async fn confirm(
    State(state): State<AppState>,
    Json(req): Json<NewsletterLinkRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    newsletter_service::confirm(&state.pool, &state.config, &req.token).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Newsletter confirmed".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/subscriptions/unsubscribe",
    tag = "Subscriptions",
    request_body = NewsletterLinkRequest,
    responses((status = 200, description = "The address was removed", body = ApiResponse<MessageResponse>))
)]
pub async fn unsubscribe(
    State(state): State<AppState>,
    Json(req): Json<NewsletterLinkRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    newsletter_service::unsubscribe(&state.pool, &state.config, &req.token).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Unsubscribed".to_string(),
        reset_token: None,
    })))
}
