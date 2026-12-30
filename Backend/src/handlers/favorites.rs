use crate::dto::common::{ApiResponse, PaginatedResponse};
use crate::dto::property::{FavoriteToggleResponse, FavoritesQuery};
use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::models::property::PropertyDto;
use crate::services::favorite_service;
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/api/v1/favorites",
    tag = "Favorites",
    security(("bearer_auth" = [])),
    params(FavoritesQuery),
    responses((status = 200, description = "Paginated favorite properties", body = PaginatedResponse<PropertyDto>))
)]
pub async fn list_favorites(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<FavoritesQuery>,
) -> AppResult<Json<PaginatedResponse<PropertyDto>>> {
    let res = favorite_service::list_favorites(&state.pool, user.id, query).await?;
    Ok(Json(res))
}

#[utoipa::path(
    post,
    path = "/api/v1/favorites/{property_id}",
    tag = "Favorites",
    security(("bearer_auth" = [])),
    params(("property_id" = Uuid, Path, description = "Property UUID")),
    responses((status = 201, description = "Added to favorites", body = ApiResponse<FavoriteToggleResponse>))
)]
pub async fn add_favorite(
    State(state): State<AppState>,
    user: AuthUser,
    Path(property_id): Path<Uuid>,
) -> AppResult<(StatusCode, Json<ApiResponse<FavoriteToggleResponse>>)> {
    favorite_service::add_favorite(&state.pool, user.id, property_id).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(FavoriteToggleResponse {
            property_id,
            is_favorite: true,
        })),
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/favorites/{property_id}",
    tag = "Favorites",
    security(("bearer_auth" = [])),
    params(("property_id" = Uuid, Path, description = "Property UUID")),
    responses((status = 204, description = "Removed from favorites"))
)]
pub async fn remove_favorite(
    State(state): State<AppState>,
    user: AuthUser,
    Path(property_id): Path<Uuid>,
) -> AppResult<StatusCode> {
    favorite_service::remove_favorite(&state.pool, user.id, property_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
