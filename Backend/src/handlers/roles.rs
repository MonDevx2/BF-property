use crate::dto::common::{ApiResponse, MessageResponse};
use crate::dto::agency::{CreateRoleApplicationRequest, DecideRoleApplicationRequest};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AdminUser, AuthUser};
use crate::models::agency::{AdminRoleApplicationItem, RoleApplication};
use crate::services::role_service;
use crate::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    post,
    path = "/api/v1/role-applications",
    tag = "Roles",
    security(("bearer_auth" = [])),
    request_body = CreateRoleApplicationRequest,
    responses((status = 201, description = "Application sent", body = ApiResponse<RoleApplication>))
)]
pub async fn apply(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateRoleApplicationRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<RoleApplication>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let data = role_service::apply(&state.pool, &user, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(data))))
}

#[utoipa::path(
    get,
    path = "/api/v1/role-applications/mine",
    tag = "Roles",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Latest application", body = ApiResponse<Option<RoleApplication>>))
)]
pub async fn my_application(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Option<RoleApplication>>>> {
    let data = role_service::latest_application(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/role-applications",
    tag = "Admin",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Applications, open ones first", body = ApiResponse<Vec<AdminRoleApplicationItem>>))
)]
pub async fn list_applications(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<ApiResponse<Vec<AdminRoleApplicationItem>>>> {
    let data = role_service::list_applications(&state.pool).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/role-applications/{id}",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Application decided id")),
    request_body = DecideRoleApplicationRequest,
    responses((status = 200, description = "Application decided", body = ApiResponse<MessageResponse>))
)]
pub async fn decide_application(
    State(state): State<AppState>,
    AdminUser(user): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<DecideRoleApplicationRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    role_service::decide_application(&state.pool, &user, id, req).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Application decided".to_string(),
        reset_token: None,
    })))
}
