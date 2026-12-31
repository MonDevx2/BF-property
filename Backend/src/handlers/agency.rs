use crate::dto::common::{ApiResponse, MessageResponse};
use crate::dto::agency::{AnswerInvitationRequest, InviteAgentRequest, RenameAgencyRequest, TransferLeadRequest};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AuthUser};
use crate::models::agency::{AgencyInvitation, AgencyResponse, TeamLead};
use crate::services::agency_service;
use crate::AppState;
use axum::extract::{Path, State};
use axum::Json;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/v1/agency",
    tag = "Agency",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "The agency you run or belong to", body = ApiResponse<Option<AgencyResponse>>))
)]
pub async fn get_agency(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Option<AgencyResponse>>>> {
    let data = agency_service::get_agency(&state.pool, &user).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    put,
    path = "/api/v1/agency",
    tag = "Agency",
    security(("bearer_auth" = [])),
    request_body = RenameAgencyRequest,
    responses((status = 200, description = "Agency renamed", body = ApiResponse<MessageResponse>))
)]
pub async fn rename_agency(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<RenameAgencyRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    agency_service::rename(&state.pool, &user, &req.name).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Agency renamed".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/agency/members",
    tag = "Agency",
    security(("bearer_auth" = [])),
    request_body = InviteAgentRequest,
    responses((status = 200, description = "Invitation sent", body = ApiResponse<MessageResponse>))
)]
pub async fn invite_member(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<InviteAgentRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    agency_service::invite(&state.pool, &user, &req.email).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Invitation sent".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    delete,
    path = "/api/v1/agency/members/{user_id}",
    tag = "Agency",
    security(("bearer_auth" = [])),
    params(("user_id" = Uuid, Path, description = "Team member removed id")),
    responses((status = 200, description = "Team member removed", body = ApiResponse<MessageResponse>))
)]
pub async fn remove_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path(user_id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    agency_service::remove_member(&state.pool, &user, user_id).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Team member removed".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/agency/invitations",
    tag = "Agency",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Invitations waiting for your answer", body = ApiResponse<Vec<AgencyInvitation>>))
)]
pub async fn list_invitations(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<AgencyInvitation>>>> {
    let data = agency_service::list_invitations(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/agency/invitations/{agency_id}",
    tag = "Agency",
    security(("bearer_auth" = [])),
    params(("agency_id" = Uuid, Path, description = "Invitation answered id")),
    request_body = AnswerInvitationRequest,
    responses((status = 200, description = "Invitation answered", body = ApiResponse<MessageResponse>))
)]
pub async fn answer_invitation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(agency_id): Path<Uuid>,
    Json(req): Json<AnswerInvitationRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    agency_service::answer_invitation(&state.pool, &user, agency_id, req.accept).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Invitation answered".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/agency/leads",
    tag = "Agency",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Customers of the whole team", body = ApiResponse<Vec<TeamLead>>))
)]
pub async fn list_team_leads(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<TeamLead>>>> {
    let data = agency_service::list_team_leads(&state.pool, &user).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/agency/leads/{id}/transfer",
    tag = "Agency",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Customer transferred id")),
    request_body = TransferLeadRequest,
    responses((status = 200, description = "Customer transferred", body = ApiResponse<MessageResponse>))
)]
pub async fn transfer_lead(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<TransferLeadRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    agency_service::transfer_lead(&state.pool, &user, id, req.to_user_id).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Customer transferred".to_string(),
        reset_token: None,
    })))
}
