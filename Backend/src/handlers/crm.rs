use crate::dto::common::{ApiResponse, MessageResponse};
use crate::dto::crm::{
    CreateAgentReviewRequest, CreateLeadRequest, LeadListQuery, UpdateLeadRequest,
};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AuthUser, OptionalAuthUser};
use crate::models::market::{
    AgentLeadDto, AgentReviewDto, AgentReviewsResponse, CalendarEventDto,
};
use crate::services::crm_service;
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/v1/agents/{id}/reviews",
    tag = "Agents",
    params(("id" = Uuid, Path, description = "Agent user UUID")),
    responses(
        (status = 200, description = "Verified agent reviews and aggregate rating", body = ApiResponse<AgentReviewsResponse>),
        (status = 404, description = "Agent not found")
    )
)]
pub async fn list_agent_reviews(
    State(state): State<AppState>,
    OptionalAuthUser(viewer): OptionalAuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<AgentReviewsResponse>>> {
    let data = crm_service::list_agent_reviews(&state.pool, id, viewer.map(|u| u.id)).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/agents/{id}/reviews",
    tag = "Agents",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Agent user UUID")),
    request_body = CreateAgentReviewRequest,
    responses(
        (status = 201, description = "Verified review created or updated", body = ApiResponse<AgentReviewDto>),
        (status = 400, description = "Cannot review yourself"),
        (status = 403, description = "No prior verified interaction"),
        (status = 404, description = "Agent not found")
    )
)]
pub async fn upsert_agent_review(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateAgentReviewRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<AgentReviewDto>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let data = crm_service::create_or_update_review(&state.pool, id, user.id, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(data))))
}

#[utoipa::path(
    get,
    path = "/api/v1/crm/leads",
    tag = "CRM",
    security(("bearer_auth" = [])),
    params(LeadListQuery),
    responses((status = 200, description = "Owner CRM leads pipeline", body = ApiResponse<Vec<AgentLeadDto>>))
)]
pub async fn list_leads(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<LeadListQuery>,
) -> AppResult<Json<ApiResponse<Vec<AgentLeadDto>>>> {
    let items = crm_service::list_leads(&state.pool, user.id, query.stage.as_deref()).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    post,
    path = "/api/v1/crm/leads",
    tag = "CRM",
    security(("bearer_auth" = [])),
    request_body = CreateLeadRequest,
    responses(
        (status = 201, description = "Lead created", body = ApiResponse<AgentLeadDto>),
        (status = 422, description = "Validation error")
    )
)]
pub async fn create_lead(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateLeadRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<AgentLeadDto>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    crate::models::role::require_professional(&user.role)?;
    let data = crm_service::create_lead(&state.pool, user.id, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(data))))
}

#[utoipa::path(
    patch,
    path = "/api/v1/crm/leads/{id}",
    tag = "CRM",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Lead UUID")),
    request_body = UpdateLeadRequest,
    responses(
        (status = 200, description = "Lead updated", body = ApiResponse<AgentLeadDto>),
        (status = 404, description = "Lead not found")
    )
)]
pub async fn update_lead(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateLeadRequest>,
) -> AppResult<Json<ApiResponse<AgentLeadDto>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let data = crm_service::update_lead(&state.pool, user.id, id, req).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/crm/leads/{id}",
    tag = "CRM",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Lead UUID")),
    responses(
        (status = 200, description = "Lead deleted", body = ApiResponse<MessageResponse>),
        (status = 404, description = "Lead not found")
    )
)]
pub async fn delete_lead(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    crm_service::delete_lead(&state.pool, user.id, id).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Lead deleted".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/crm/calendar",
    tag = "CRM",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Unified viewing and follow-up calendar", body = ApiResponse<Vec<CalendarEventDto>>))
)]
pub async fn list_calendar(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<CalendarEventDto>>>> {
    let items = crm_service::list_calendar_events(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/crm/calendar.ics",
    tag = "CRM",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "RFC 5545 iCalendar export", content_type = "text/calendar"))
)]
pub async fn export_calendar_ics(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Response> {
    let items = crm_service::list_calendar_events(&state.pool, user.id).await?;
    let ics = crm_service::build_ics_calendar(&items);
    let mut resp = (StatusCode::OK, ics).into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/calendar; charset=utf-8"),
    );
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"bf-property-calendar.ics\""),
    );
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store, no-cache, must-revalidate"),
    );
    Ok(resp)
}
