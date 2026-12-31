use crate::dto::alert::CreateSavedSearchRequest;
use crate::dto::common::{ApiResponse, MessageResponse};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::alert::{NotificationItem, NotificationsResponse, SavedSearch};
use crate::services::push_service::PushConfig;
use crate::services::{notification_service, push_service};
use crate::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/v1/saved-searches",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Saved searches", body = ApiResponse<Vec<SavedSearch>>))
)]
pub async fn list_saved_searches(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<SavedSearch>>>> {
    let items = notification_service::list_saved_searches(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/saved-searches",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    request_body = CreateSavedSearchRequest,
    responses((status = 201, description = "Saved search created", body = ApiResponse<SavedSearch>))
)]
pub async fn create_saved_search(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateSavedSearchRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<SavedSearch>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = notification_service::create_saved_search(&state.pool, user.id, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(item))))
}

#[utoipa::path(
    delete,
    path = "/api/v1/saved-searches/{id}",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Saved search UUID")),
    responses((status = 200, description = "Saved search deleted", body = ApiResponse<MessageResponse>))
)]
pub async fn delete_saved_search(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    notification_service::delete_saved_search(&state.pool, user.id, id).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Saved search deleted".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/notifications",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "User notifications", body = ApiResponse<NotificationsResponse>))
)]
pub async fn list_notifications(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<NotificationsResponse>>> {
    let data = notification_service::list_notifications(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/notifications/{id}/read",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Notification UUID")),
    responses((status = 200, description = "Notification marked read", body = ApiResponse<NotificationItem>))
)]
pub async fn mark_notification_read(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<NotificationItem>>> {
    let item = notification_service::mark_read(&state.pool, user.id, id).await?;
    Ok(Json(ApiResponse::new(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/notifications/read-all",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "All notifications marked read", body = ApiResponse<MessageResponse>))
)]
pub async fn mark_all_notifications_read(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    notification_service::mark_all_read(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "All notifications marked as read".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/notifications/push-config",
    tag = "Alerts",
    responses((status = 200, description = "How this server sends push alerts", body = ApiResponse<PushConfig>))
)]
pub async fn push_config(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<PushConfig>>> {
    let data = push_service::push_config(&state.pool, &state.config).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/notifications/devices",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Registered push devices", body = ApiResponse<Vec<crate::models::chat::PushSubscriptionItem>>))
)]
pub async fn list_push_devices(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<crate::models::chat::PushSubscriptionItem>>>> {
    let items = notification_service::list_push_devices(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/notifications/devices",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    request_body = crate::dto::chat::RegisterPushDeviceRequest,
    responses((status = 201, description = "Push device registered", body = ApiResponse<crate::models::chat::PushSubscriptionItem>))
)]
pub async fn register_push_device(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<crate::dto::chat::RegisterPushDeviceRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<crate::models::chat::PushSubscriptionItem>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = notification_service::register_push_device(
        &state.pool,
        &state.config,
        user.id,
        &req.platform,
        &req.endpoint_or_token,
        req.p256dh.as_deref(),
        req.auth_secret.as_deref(),
        req.enabled.unwrap_or(true),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(item))))
}

#[utoipa::path(
    delete,
    path = "/api/v1/notifications/devices/{id}",
    tag = "Alerts",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Push device subscription UUID")),
    responses((status = 200, description = "Push device deleted", body = ApiResponse<MessageResponse>))
)]
pub async fn delete_push_device(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    notification_service::delete_push_device(&state.pool, user.id, id).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Push device removed".to_string(),
        reset_token: None,
    })))
}
