use crate::dto::common::ApiResponse;
use crate::models::reference::{build_reference_options, ReferenceOptions, THAI_PROVINCES};
use crate::services::exchange_rate_service::ExchangeRatesDto;
use crate::AppState;
use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
pub struct ExchangeRatesQuery {
    /// Set to true to bypass cache and fetch fresh rates from upstream providers.
    pub refresh: Option<bool>,
}

#[utoipa::path(
    get,
    path = "/api/v1/reference/provinces",
    tag = "Reference",
    responses((status = 200, description = "All 77 Thai provinces", body = ApiResponse<Vec<String>>))
)]
pub async fn provinces() -> Json<ApiResponse<Vec<String>>> {
    let list = THAI_PROVINCES.iter().map(|s| (*s).to_string()).collect();
    Json(ApiResponse::new(list))
}

#[utoipa::path(
    get,
    path = "/api/v1/reference/options",
    tag = "Reference",
    responses((status = 200, description = "Canonical property enums and live exchange rates", body = ApiResponse<ReferenceOptions>))
)]
pub async fn options(State(state): State<AppState>) -> Json<ApiResponse<ReferenceOptions>> {
    let mut opts = build_reference_options();
    opts.currency_rates = state.exchange_rates.get_rates(false).await.rates;
    Json(ApiResponse::new(opts))
}

#[utoipa::path(
    get,
    path = "/api/v1/reference/exchange-rates",
    tag = "Reference",
    params(ExchangeRatesQuery),
    responses((status = 200, description = "Real-time THB/USD/CNY exchange rates", body = ApiResponse<ExchangeRatesDto>))
)]
pub async fn exchange_rates(
    State(state): State<AppState>,
    Query(query): Query<ExchangeRatesQuery>,
) -> Json<ApiResponse<ExchangeRatesDto>> {
    let force_refresh = query.refresh.unwrap_or(false);
    let dto = state.exchange_rates.get_rates(force_refresh).await;
    Json(ApiResponse::new(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/reference/bank-rates",
    tag = "Reference",
    responses((status = 200, description = "Active configurable Thai bank mortgage interest rates", body = ApiResponse<Vec<crate::models::market::BankInterestRate>>))
)]
pub async fn bank_rates(
    State(state): State<AppState>,
) -> crate::error::AppResult<Json<ApiResponse<Vec<crate::models::market::BankInterestRate>>>> {
    let items = crate::services::market_service::list_bank_rates(&state.pool, false).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/reference/transit-stations",
    tag = "Reference",
    responses((status = 200, description = "Curated Bangkok BTS/MRT/ARL/Red/Yellow/Pink/Purple stations", body = ApiResponse<Vec<crate::models::transit::TransitStation>>))
)]
pub async fn transit_stations() -> Json<ApiResponse<Vec<crate::models::transit::TransitStation>>> {
    Json(ApiResponse::new(
        crate::models::transit::THAI_TRANSIT_STATIONS.to_vec(),
    ))
}
