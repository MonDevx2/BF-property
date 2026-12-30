use crate::dto::common::ApiResponse;
use crate::dto::inquiry::{
    CreateInquiryReplyRequest, CreateInquiryRequest, UpdateAppointmentStatusRequest,
};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AuthUser, OptionalAuthUser};
use crate::models::inquiry::{ContactInquiry, InquiryReply, MyInquiriesResponse};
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
    OptionalAuthUser(sender): OptionalAuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateInquiryRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<ContactInquiry>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let inquiry = inquiry_service::create_inquiry(
        &state.pool,
        &state.mailer,
        id,
        sender.map(|u| u.id),
        req,
    )
    .await?;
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

#[utoipa::path(
    get,
    path = "/api/v1/inquiries/mine",
    tag = "Inquiries",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Received and sent inquiries", body = ApiResponse<MyInquiriesResponse>))
)]
pub async fn my_inquiries(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<MyInquiriesResponse>>> {
    let res = inquiry_service::list_my_inquiries(
        &state.pool,
        user.id,
        &user.email,
        user.email_verified,
    )
    .await?;
    Ok(Json(ApiResponse::new(res)))
}

#[utoipa::path(
    get,
    path = "/api/v1/inquiries/{id}/replies",
    tag = "Inquiries",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Inquiry UUID")),
    responses((status = 200, description = "Inquiry replies", body = ApiResponse<Vec<InquiryReply>>))
)]
pub async fn list_replies(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<Vec<InquiryReply>>>> {
    let items = inquiry_service::list_replies(
        &state.pool,
        id,
        user.id,
        &user.email,
        &user.role,
        user.email_verified,
    )
    .await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/inquiries/{id}/replies",
    tag = "Inquiries",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Inquiry UUID")),
    request_body = CreateInquiryReplyRequest,
    responses((status = 201, description = "Reply added", body = ApiResponse<InquiryReply>))
)]
pub async fn create_reply(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateInquiryReplyRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<InquiryReply>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let reply = inquiry_service::add_reply(
        &state.pool,
        &state.mailer,
        id,
        user.id,
        &user.email,
        &user.role,
        user.email_verified,
        req,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(reply))))
}

#[utoipa::path(
    patch,
    path = "/api/v1/inquiries/{id}/appointment",
    tag = "Inquiries",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Inquiry UUID")),
    request_body = UpdateAppointmentStatusRequest,
    responses((status = 200, description = "Appointment updated", body = ApiResponse<ContactInquiry>))
)]
pub async fn update_appointment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateAppointmentStatusRequest>,
) -> AppResult<Json<ApiResponse<ContactInquiry>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = inquiry_service::update_appointment_status(
        &state.pool,
        &state.mailer,
        id,
        user.id,
        &user.role,
        &req.appointment_status,
    )
    .await?;
    Ok(Json(ApiResponse::new(item)))
}
