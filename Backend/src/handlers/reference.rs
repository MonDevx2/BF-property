use crate::dto::common::ApiResponse;
use crate::models::reference::{build_reference_options, ReferenceOptions, THAI_PROVINCES};
use axum::Json;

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
    responses((status = 200, description = "Canonical property enums and exchange rates", body = ApiResponse<ReferenceOptions>))
)]
pub async fn options() -> Json<ApiResponse<ReferenceOptions>> {
    Json(ApiResponse::new(build_reference_options()))
}
