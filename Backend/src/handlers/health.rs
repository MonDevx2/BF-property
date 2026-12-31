use crate::dto::common::{AnnouncementDto, ApiResponse, HealthResponse, SystemStatusResponse};
use crate::error::AppError;
use crate::AppState;
use axum::extract::State;
use axum::Json;
use serde_json::Value;

#[utoipa::path(
    get,
    path = "/health",
    tag = "System",
    responses((status = 200, description = "Liveness check", body = ApiResponse<HealthResponse>))
)]
pub async fn liveness() -> Json<ApiResponse<HealthResponse>> {
    Json(ApiResponse::new(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}

#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "System",
    responses(
        (status = 200, description = "Database is ready", body = ApiResponse<HealthResponse>),
        (status = 503, description = "Database unavailable")
    )
)]
pub async fn readiness(
    State(state): State<AppState>,
) -> Result<
    Json<ApiResponse<HealthResponse>>,
    (axum::http::StatusCode, Json<ApiResponse<HealthResponse>>),
> {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => Ok(Json(ApiResponse::new(HealthResponse {
            status: "ready".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }))),
        Err(_) => Err((
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiResponse::new(HealthResponse {
                status: "unavailable".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            })),
        )),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/system/status",
    tag = "System",
    responses((status = 200, description = "Maintenance and announcement status", body = ApiResponse<SystemStatusResponse>))
)]
pub async fn system_status(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<SystemStatusResponse>>, AppError> {
    let rows: Vec<(String, Value)> = sqlx::query_as(
        "SELECT key, value FROM system_settings WHERE key IN ('maintenance', 'announcement')",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut maintenance = false;
    let mut announcement = AnnouncementDto {
        active: false,
        text: None,
    };

    for (k, v) in rows {
        if k == "maintenance" {
            maintenance = v.as_bool().unwrap_or(false);
        } else if k == "announcement" {
            announcement.active = v.get("active").and_then(|x| x.as_bool()).unwrap_or(false);
            announcement.text = v
                .get("text")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
        }
    }

    Ok(Json(ApiResponse::new(SystemStatusResponse {
        maintenance,
        announcement,
        hotels_enabled: state.config.hotels_enabled(),
        boost_price: state.config.boost_sale.as_ref().map(|s| s.price),
    })))
}
