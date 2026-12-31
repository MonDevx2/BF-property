use crate::config::BoostSale;
use crate::dto::boost::{AdminBoostOrder, BoostOrder, BoostPayment, DecideBoostOrderRequest};
use crate::dto::common::ApiResponse;
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AdminUser, AuthUser};
use crate::services::boost_service;
use crate::utils::upload::slip_data_url;
use crate::AppState;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;
use validator::Validate;

fn sale(state: &AppState) -> AppResult<&BoostSale> {
    state
        .config
        .boost_sale
        .as_ref()
        .ok_or_else(|| AppError::NotFound("Boosts are free here".to_string()))
}

#[utoipa::path(
    post,
    path = "/api/v1/properties/{id}/boost-orders",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    responses(
        (status = 200, description = "The open order of this listing, with its PromptPay QR", body = ApiResponse<BoostPayment>),
        (status = 404, description = "Boosts are free here")
    )
)]
pub async fn order(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<BoostPayment>>> {
    let payment = boost_service::order(&state.pool, sale(&state)?, id, user.id).await?;
    Ok(Json(ApiResponse::new(payment)))
}

#[utoipa::path(
    get,
    path = "/api/v1/boost-orders",
    tag = "Properties",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "My boost orders, newest first", body = ApiResponse<Vec<BoostOrder>>))
)]
pub async fn mine(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<BoostOrder>>>> {
    Ok(Json(ApiResponse::new(boost_service::mine(&state.pool, user.id).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/boost-orders/{id}/slip",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Boost order UUID")),
    responses(
        (status = 200, description = "The slip waits for an admin", body = ApiResponse<BoostOrder>),
        (status = 409, description = "The slip was already used")
    )
)]
pub async fn send_slip(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<BoostOrder>>> {
    sale(&state)?;
    let invalid = |e| AppError::BadRequest(format!("Invalid multipart payload: {e}"));
    let mut slip = None;
    while let Some(field) = multipart.next_field().await.map_err(invalid)? {
        if field.name() == Some("slip") {
            slip = Some(field.bytes().await.map_err(invalid)?);
        }
    }
    let slip = slip
        .filter(|b| !b.is_empty())
        .ok_or_else(|| AppError::BadRequest("Please attach the payment slip".to_string()))?;
    let slip = slip_data_url(slip.to_vec()).await?;
    let order = boost_service::send_slip(&state.pool, id, user.id, &slip).await?;
    Ok(Json(ApiResponse::new(order)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/boost-orders/{id}",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Boost order UUID")),
    responses((status = 204, description = "Cancelled before a slip was sent"))
)]
pub async fn cancel(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    boost_service::cancel(&state.pool, id, user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/boost-orders",
    tag = "Admin",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Slips to check, then the latest decisions", body = ApiResponse<Vec<AdminBoostOrder>>))
)]
pub async fn list_for_admin(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<ApiResponse<Vec<AdminBoostOrder>>>> {
    Ok(Json(ApiResponse::new(boost_service::list_for_admin(&state.pool).await?)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/boost-orders/{id}",
    tag = "Admin",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Boost order UUID")),
    request_body = DecideBoostOrderRequest,
    responses(
        (status = 204, description = "Decided"),
        (status = 409, description = "Someone else already decided")
    )
)]
pub async fn decide(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<DecideBoostOrderRequest>,
) -> AppResult<StatusCode> {
    req.validate().map_err(AppError::from_validation_errors)?;
    boost_service::decide(&state.pool, &state.mailer, admin.id, &admin.email, id, req).await?;
    Ok(StatusCode::NO_CONTENT)
}
