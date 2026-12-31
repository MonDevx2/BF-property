use crate::dto::admin::{
    AdminListQuery, AdminOverviewResponse, AdminPropertyItem, AdminUserItem,
    ReviewPropertyRequest, SuspendUserRequest, UpdateSystemSettingsRequest, UpdateUserRoleRequest,
    VerifyPropertyRequest,
};
use crate::dto::common::{ApiResponse, PaginatedResponse, SystemStatusResponse};
use crate::dto::report::UpdateReportStatusRequest;
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AdminUser, StaffUser};
use crate::models::role;
use crate::models::report::{AdminReportItem, PropertyReport};
use crate::services::hrm_client::HrmClient;
use crate::services::{admin_service, review_service, role_service, staff_service};
use crate::services::audit_service::SecurityAuditLog;
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/v1/admin/overview",
    tag = "Admin",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Admin KPI overview", body = ApiResponse<AdminOverviewResponse>),
        (status = 403, description = "Admin only")
    )
)]
pub async fn overview(
    State(state): State<AppState>,
    _staff: StaffUser,
) -> AppResult<Json<ApiResponse<AdminOverviewResponse>>> {
    let data = admin_service::get_overview(&state.pool).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/users",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(AdminListQuery),
    responses((status = 200, description = "Users list", body = PaginatedResponse<AdminUserItem>))
)]
pub async fn list_users(
    State(state): State<AppState>,
    StaffUser(staff): StaffUser,
    Query(query): Query<AdminListQuery>,
) -> AppResult<Json<PaginatedResponse<AdminUserItem>>> {
    let mut data = admin_service::list_users(&state.pool, query).await?;
    if staff.role != role::ADMIN {
        // Moderators find and suspend accounts; they do not need phone numbers for that.
        data.data.iter_mut().for_each(|u| u.phone = None);
    }
    Ok(Json(data))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/users/{id}/role",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    request_body = UpdateUserRoleRequest,
    responses((status = 200, description = "Role updated", body = ApiResponse<AdminUserItem>))
)]
pub async fn update_user_role(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserRoleRequest>,
) -> AppResult<Json<ApiResponse<AdminUserItem>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let data =
        role_service::update_user_role(&state.pool, admin.id, &admin.email, id, &req.role).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/properties",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(AdminListQuery),
    responses((status = 200, description = "All properties for moderation", body = PaginatedResponse<AdminPropertyItem>))
)]
pub async fn list_properties(
    State(state): State<AppState>,
    _staff: StaffUser,
    Query(query): Query<AdminListQuery>,
) -> AppResult<Json<PaginatedResponse<AdminPropertyItem>>> {
    let data = admin_service::list_properties(&state.pool, query).await?;
    Ok(Json(data))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/properties/{id}/verify",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = VerifyPropertyRequest,
    responses((status = 200, description = "Verification toggled", body = ApiResponse<AdminPropertyItem>))
)]
pub async fn verify_property(
    State(state): State<AppState>,
    StaffUser(admin): StaffUser,
    Path(id): Path<Uuid>,
    Json(req): Json<VerifyPropertyRequest>,
) -> AppResult<Json<ApiResponse<AdminPropertyItem>>> {
    let data = admin_service::set_property_verified(
        &state.pool,
        admin.id,
        &admin.email,
        &admin.role,
        id,
        req.is_verified,
    )
    .await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/properties/{id}",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    responses((status = 204, description = "Property deleted"))
)]
pub async fn delete_property(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    admin_service::force_delete_property(
        &state.pool,
        &state.config.upload_dir,
        admin.id,
        &admin.email,
        id,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/reports",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(AdminListQuery),
    responses((status = 200, description = "Moderation reports", body = ApiResponse<Vec<AdminReportItem>>))
)]
pub async fn list_reports(
    State(state): State<AppState>,
    _staff: StaffUser,
    Query(query): Query<AdminListQuery>,
) -> AppResult<Json<ApiResponse<Vec<AdminReportItem>>>> {
    let data = admin_service::list_reports(&state.pool, query.status.as_deref()).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/reports/{id}",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Report UUID")),
    request_body = UpdateReportStatusRequest,
    responses((status = 200, description = "Report updated", body = ApiResponse<PropertyReport>))
)]
pub async fn update_report(
    State(state): State<AppState>,
    StaffUser(admin): StaffUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateReportStatusRequest>,
) -> AppResult<Json<ApiResponse<PropertyReport>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let data =
        admin_service::update_report_status(
            &state.pool,
            admin.id,
            &admin.email,
            &admin.role,
            id,
            req,
        )
        .await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/system/settings",
    tag = "Admin",
    security(("bearer_auth" = [])),
    request_body = UpdateSystemSettingsRequest,
    responses((status = 200, description = "System settings updated", body = ApiResponse<SystemStatusResponse>))
)]
pub async fn update_system_settings(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Json(req): Json<UpdateSystemSettingsRequest>,
) -> AppResult<Json<ApiResponse<SystemStatusResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let data = admin_service::update_system_settings(
        &state.pool,
        admin.id,
        &admin.email,
        req,
        &state.config,
    )
    .await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/users/{id}/link-hrm",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    responses(
        (status = 204, description = "From now on this person signs in with BF-HRM"),
        (status = 404, description = "Nobody in BF-HRM has this email and access to BF-property")
    )
)]
pub async fn link_hrm(
    State(state): State<AppState>,
    Extension(hrm): Extension<HrmClient>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    staff_service::link(&state.pool, &hrm, admin.id, &admin.email, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/audit-logs",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(AdminListQuery),
    responses((status = 200, description = "Security audit log events", body = ApiResponse<Vec<SecurityAuditLog>>))
)]
pub async fn list_audit_logs(
    State(state): State<AppState>,
    _admin: AdminUser,
    Query(query): Query<AdminListQuery>,
) -> AppResult<Json<ApiResponse<Vec<SecurityAuditLog>>>> {
    let data = admin_service::list_audit_logs(&state.pool, query.limit.unwrap_or(50)).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/properties/{id}/feature",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = crate::dto::admin::FeaturePropertyRequest,
    responses((status = 200, description = "Featured flag updated", body = ApiResponse<AdminPropertyItem>))
)]
pub async fn feature_property(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::dto::admin::FeaturePropertyRequest>,
) -> AppResult<Json<ApiResponse<AdminPropertyItem>>> {
    let data = admin_service::set_property_featured(
        &state.pool,
        admin.id,
        &admin.email,
        id,
        req.is_featured,
        req.days,
    )
    .await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/users/{id}/verify-agent",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    request_body = crate::dto::admin::VerifyAgentRequest,
    responses((status = 200, description = "Verified agent flag updated", body = ApiResponse<AdminUserItem>))
)]
pub async fn verify_agent(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::dto::admin::VerifyAgentRequest>,
) -> AppResult<Json<ApiResponse<AdminUserItem>>> {
    let data = role_service::set_agent_verified(
        &state.pool,
        admin.id,
        &admin.email,
        id,
        req.is_verified_agent,
    )
    .await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/chat-reports",
    tag = "Admin",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Chat abuse reports", body = ApiResponse<Vec<crate::models::chat::ChatReportItem>>))
)]
pub async fn list_chat_reports(
    State(state): State<AppState>,
    _staff: StaffUser,
) -> AppResult<Json<ApiResponse<Vec<crate::models::chat::ChatReportItem>>>> {
    let items = crate::services::chat_service::list_chat_reports_admin(&state.pool).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/chat-reports/{id}",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Chat report UUID")),
    request_body = crate::dto::admin::UpdateChatReportRequest,
    responses((status = 200, description = "Chat report updated", body = ApiResponse<crate::models::chat::ChatReportItem>))
)]
pub async fn update_chat_report(
    State(state): State<AppState>,
    _staff: StaffUser,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::dto::admin::UpdateChatReportRequest>,
) -> AppResult<Json<ApiResponse<crate::models::chat::ChatReportItem>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = crate::services::chat_service::update_chat_report_admin(
        &state.pool,
        id,
        &req.status,
        req.admin_note.as_deref(),
    )
    .await?;
    Ok(Json(ApiResponse::new(item)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/bank-rates",
    tag = "Admin",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "All bank interest rates (including inactive)", body = ApiResponse<Vec<crate::models::market::BankInterestRate>>))
)]
pub async fn list_bank_rates(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<ApiResponse<Vec<crate::models::market::BankInterestRate>>>> {
    let items = crate::services::market_service::list_bank_rates(&state.pool, true).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/bank-rates",
    tag = "Admin",
    security(("bearer_auth" = [])),
    request_body = crate::dto::admin::UpsertBankRateRequest,
    responses((status = 201, description = "Bank rate created", body = ApiResponse<crate::models::market::BankInterestRate>))
)]
pub async fn create_bank_rate(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Json(req): Json<crate::dto::admin::UpsertBankRateRequest>,
) -> AppResult<(
    axum::http::StatusCode,
    Json<ApiResponse<crate::models::market::BankInterestRate>>,
)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = crate::services::market_service::create_bank_rate(
        &state.pool,
        admin.id,
        &admin.email,
        req,
    )
    .await?;
    Ok((axum::http::StatusCode::CREATED, Json(ApiResponse::new(item))))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/bank-rates/{id}",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bank rate UUID")),
    request_body = crate::dto::admin::UpsertBankRateRequest,
    responses((status = 200, description = "Bank rate updated", body = ApiResponse<crate::models::market::BankInterestRate>))
)]
pub async fn update_bank_rate(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::dto::admin::UpsertBankRateRequest>,
) -> AppResult<Json<ApiResponse<crate::models::market::BankInterestRate>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = crate::services::market_service::update_bank_rate(
        &state.pool,
        admin.id,
        &admin.email,
        id,
        req,
    )
    .await?;
    Ok(Json(ApiResponse::new(item)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/bank-rates/{id}",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bank rate UUID")),
    responses((status = 204, description = "Bank rate deleted"))
)]
pub async fn delete_bank_rate(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
) -> AppResult<axum::http::StatusCode> {
    crate::services::market_service::delete_bank_rate(&state.pool, admin.id, &admin.email, id)
        .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/properties/{id}/review",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = ReviewPropertyRequest,
    responses(
        (status = 200, description = "Listing approved or turned down", body = ApiResponse<AdminPropertyItem>),
        (status = 403, description = "Moderator or admin only, and never your own listing"),
        (status = 409, description = "The owner changed the listing after you opened it")
    )
)]
pub async fn review_property(
    State(state): State<AppState>,
    StaffUser(staff): StaffUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ReviewPropertyRequest>,
) -> AppResult<Json<ApiResponse<AdminPropertyItem>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let data = review_service::review_listing(&state.pool, &state.mailer, &staff, id, req).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/users/{id}/suspend",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    request_body = SuspendUserRequest,
    responses((status = 200, description = "Suspension set or lifted", body = ApiResponse<AdminUserItem>))
)]
pub async fn suspend_user(
    State(state): State<AppState>,
    StaffUser(staff): StaffUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SuspendUserRequest>,
) -> AppResult<Json<ApiResponse<AdminUserItem>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let mut data = review_service::suspend_user(&state.pool, &staff, id, req).await?;
    if staff.role != role::ADMIN {
        data.phone = None;
    }
    Ok(Json(ApiResponse::new(data)))
}
