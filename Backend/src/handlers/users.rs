use crate::dto::common::ApiResponse;
use crate::dto::user::{UpdateLocaleRequest, UpdateProfileRequest};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::user::UserProfile;
use crate::services::{notification_service, user_service};
use crate::utils::upload::save_image_bytes;
use crate::AppState;
use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::Json;
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/v1/users/me",
    tag = "Users",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Current user profile", body = ApiResponse<UserProfile>))
)]
pub async fn get_me(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<UserProfile>>> {
    let profile = user_service::get_profile(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(profile)))
}

#[utoipa::path(
    put,
    path = "/api/v1/users/me",
    tag = "Users",
    security(("bearer_auth" = [])),
    request_body = UpdateProfileRequest,
    responses((status = 200, description = "Updated user profile", body = ApiResponse<UserProfile>))
)]
pub async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<Json<ApiResponse<UserProfile>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let profile = user_service::update_profile(&state.pool, user.id, req).await?;
    Ok(Json(ApiResponse::new(profile)))
}

#[utoipa::path(
    put,
    path = "/api/v1/users/me/locale",
    tag = "Users",
    security(("bearer_auth" = [])),
    request_body = UpdateLocaleRequest,
    responses((status = 204, description = "Language of mails and push alerts saved"))
)]
pub async fn update_locale(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateLocaleRequest>,
) -> AppResult<StatusCode> {
    notification_service::set_locale(&state.pool, user.id, &req.locale).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/users/me/avatar",
    tag = "Users",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Avatar updated", body = ApiResponse<UserProfile>))
)]
pub async fn upload_avatar(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<UserProfile>>> {
    let field = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Invalid multipart payload: {e}")))?
        .ok_or_else(|| AppError::BadRequest("No image file provided".to_string()))?;

    let bytes = field
        .bytes()
        .await
        .map_err(|e| AppError::BadRequest(format!("Failed to read uploaded file: {e}")))?;

    let saved = save_image_bytes(&state.config.upload_dir, "avatars", &bytes).await?;
    let profile = user_service::update_avatar(
        &state.pool,
        &state.config.upload_dir,
        user.id,
        saved.thumbnail,
    )
    .await?;
    Ok(Json(ApiResponse::new(profile)))
}
