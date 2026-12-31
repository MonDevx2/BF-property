use crate::dto::common::ApiResponse;
use crate::dto::property::BoostPropertyRequest;
use crate::error::AppResult;
use crate::middleware::auth::{AuthUser, OptionalAuthUser};
use crate::models::market::{AgentProfileResponse, AgentSummary, MarketStatsResponse, PriceEstimateResponse};
use crate::models::property::PropertyDto;
use crate::services::{market_service, property_service};
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct PriceEstimateQuery {
    pub province: Option<String>,
    pub district: Option<String>,
    pub property_type: Option<i16>,
    pub listing_intent: Option<String>,
    pub property_size: Option<f64>,
}

#[utoipa::path(
    get,
    path = "/api/v1/agents",
    tag = "Agents",
    responses((status = 200, description = "Public agent directory", body = ApiResponse<Vec<AgentSummary>>))
)]
pub async fn list_agents(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<AgentSummary>>>> {
    let items = market_service::list_agents(&state.pool).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/agents/{id}",
    tag = "Agents",
    params(("id" = Uuid, Path, description = "Agent user UUID")),
    responses(
        (status = 200, description = "Public agent profile and listings", body = ApiResponse<AgentProfileResponse>),
        (status = 404, description = "Agent not found")
    )
)]
pub async fn get_agent(
    State(state): State<AppState>,
    OptionalAuthUser(viewer): OptionalAuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<AgentProfileResponse>>> {
    let data = market_service::get_agent_profile(&state.pool, id, viewer.map(|u| u.id)).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/{id_or_slug}/market-stats",
    tag = "Market",
    params(("id_or_slug" = String, Path, description = "Property UUID or slug")),
    responses(
        (status = 200, description = "Market price benchmark vs district/province", body = ApiResponse<MarketStatsResponse>),
        (status = 404, description = "Property not found")
    )
)]
pub async fn market_stats(
    State(state): State<AppState>,
    Path(id_or_slug): Path<String>,
) -> AppResult<Json<ApiResponse<MarketStatsResponse>>> {
    let data = market_service::get_market_stats(&state.pool, &id_or_slug).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/reference/price-estimate",
    tag = "Reference",
    params(PriceEstimateQuery),
    responses((status = 200, description = "Suggested price range", body = ApiResponse<PriceEstimateResponse>))
)]
pub async fn price_estimate(
    State(state): State<AppState>,
    Query(query): Query<PriceEstimateQuery>,
) -> AppResult<Json<ApiResponse<PriceEstimateResponse>>> {
    let data = market_service::estimate_price(
        &state.pool,
        query.province.as_deref().unwrap_or(""),
        query.district.as_deref().unwrap_or(""),
        query.property_type.unwrap_or(1),
        query.listing_intent.as_deref().unwrap_or("sale"),
        query.property_size.unwrap_or(100.0),
    )
    .await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/properties/{id}/boost",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = BoostPropertyRequest,
    responses((status = 200, description = "Featured boost updated", body = ApiResponse<PropertyDto>))
)]
pub async fn boost_property(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<BoostPropertyRequest>,
) -> AppResult<Json<ApiResponse<PropertyDto>>> {
    let data = property_service::boost_property_owner(
        &state.pool,
        id,
        user.id,
        &user.role,
        req.is_featured,
        req.days,
        state.config.boost_sale.is_some(),
    )
    .await?;
    Ok(Json(ApiResponse::new(data)))
}
