use crate::dto::common::{ApiResponse, PaginatedResponse};
use crate::dto::property::{
    CreatePropertyRequest, MyPropertiesQuery, OwnerAnalyticsResponse, PropertyListQuery,
    RecommendedQuery, RecordShareRequest, RecordShareResponse, SitemapItem,
    UpdatePropertyStatusRequest,
};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AuthUser, OptionalAuthUser};
use crate::models::property::PropertyDto;
use crate::models::role;
use crate::services::{listing_check_service, property_service};
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/v1/properties",
    tag = "Properties",
    params(PropertyListQuery),
    responses((status = 200, description = "Paginated property list", body = PaginatedResponse<PropertyDto>))
)]
pub async fn list_properties(
    State(state): State<AppState>,
    OptionalAuthUser(viewer): OptionalAuthUser,
    Query(query): Query<PropertyListQuery>,
) -> AppResult<Json<PaginatedResponse<PropertyDto>>> {
    let viewer_id = viewer.map(|u| u.id);
    let res = property_service::list_public(&state.pool, query, viewer_id).await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/recommended",
    tag = "Properties",
    params(RecommendedQuery),
    responses((status = 200, description = "Recommended properties", body = ApiResponse<Vec<PropertyDto>>))
)]
pub async fn recommended_properties(
    State(state): State<AppState>,
    OptionalAuthUser(viewer): OptionalAuthUser,
    Query(query): Query<RecommendedQuery>,
) -> AppResult<Json<ApiResponse<Vec<PropertyDto>>>> {
    let viewer_id = viewer.map(|u| u.id);
    let items =
        property_service::list_recommended(&state.pool, query.limit.unwrap_or(8), viewer_id)
            .await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/mine",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(MyPropertiesQuery),
    responses((status = 200, description = "Current user's listings", body = PaginatedResponse<PropertyDto>))
)]
pub async fn my_properties(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<MyPropertiesQuery>,
) -> AppResult<Json<PaginatedResponse<PropertyDto>>> {
    let res = property_service::list_mine(&state.pool, user.id, query).await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/mine/analytics",
    tag = "Properties",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Owner listing analytics", body = ApiResponse<OwnerAnalyticsResponse>))
)]
pub async fn owner_analytics(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<OwnerAnalyticsResponse>>> {
    let data = property_service::get_owner_analytics(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/{id_or_slug}",
    tag = "Properties",
    params(("id_or_slug" = String, Path, description = "Property UUID or slug")),
    responses(
        (status = 200, description = "Property detail", body = ApiResponse<PropertyDto>),
        (status = 404, description = "Property not found")
    )
)]
pub async fn get_property(
    State(state): State<AppState>,
    OptionalAuthUser(viewer): OptionalAuthUser,
    Path(id_or_slug): Path<String>,
) -> AppResult<Json<ApiResponse<PropertyDto>>> {
    let is_staff = viewer.as_ref().is_some_and(|u| role::is_staff(&u.role));
    let viewer_id = viewer.map(|u| u.id);
    let item =
        property_service::get_by_id_or_slug(&state.pool, &id_or_slug, viewer_id, is_staff).await?;
    Ok(Json(ApiResponse::new(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/properties",
    tag = "Properties",
    security(("bearer_auth" = [])),
    request_body = CreatePropertyRequest,
    responses(
        (status = 201, description = "Property created", body = ApiResponse<PropertyDto>),
        (status = 422, description = "Validation error")
    )
)]
pub async fn create_property(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreatePropertyRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<PropertyDto>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item =
        property_service::create_property(
            &state.pool,
            &state.mailer,
            user.id,
            &user.email,
            &user.role,
            state.config.listing_review,
            req,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(item))))
}

#[utoipa::path(
    put,
    path = "/api/v1/properties/{id}",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = CreatePropertyRequest,
    responses(
        (status = 200, description = "Property updated", body = ApiResponse<PropertyDto>),
        (status = 403, description = "Not property owner"),
        (status = 404, description = "Property not found")
    )
)]
pub async fn update_property(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreatePropertyRequest>,
) -> AppResult<Json<ApiResponse<PropertyDto>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item =
        property_service::update_property(
            &state.pool,
            &state.mailer,
            id,
            user.id,
            &user.role,
            state.config.listing_review,
            req,
        )
        .await?;
    Ok(Json(ApiResponse::new(item)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/properties/{id}/status",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = UpdatePropertyStatusRequest,
    responses(
        (status = 200, description = "Property status updated", body = ApiResponse<PropertyDto>),
        (status = 403, description = "Not property owner")
    )
)]
pub async fn update_status(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePropertyStatusRequest>,
) -> AppResult<Json<ApiResponse<PropertyDto>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let item = 
        property_service::update_status(&state.pool, &state.mailer, id, user.id, req.status)
            .await?;
    Ok(Json(ApiResponse::new(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/properties/{id}/still-available",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    responses(
        (status = 200, description = "Confirmed, and public again if it was hidden", body = ApiResponse<PropertyDto>),
        (status = 403, description = "Not property owner")
    )
)]
pub async fn still_available(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<PropertyDto>>> {
    let item = listing_check_service::confirm(&state.pool, id, user.id).await?;
    Ok(Json(ApiResponse::new(item)))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/sitemap",
    tag = "Properties",
    responses((status = 200, description = "Every public listing, for search engines", body = ApiResponse<Vec<SitemapItem>>))
)]
pub async fn sitemap(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<SitemapItem>>>> {
    Ok(Json(ApiResponse::new(property_service::sitemap(&state.pool).await?)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/properties/{id}",
    tag = "Properties",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Property UUID")),
    responses(
        (status = 204, description = "Property deleted"),
        (status = 403, description = "Not property owner")
    )
)]
pub async fn delete_property(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    property_service::delete_property(&state.pool, &state.config.upload_dir, id, user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/properties/{id}/share",
    tag = "Properties",
    params(("id" = Uuid, Path, description = "Property UUID")),
    request_body = RecordShareRequest,
    responses(
        (status = 200, description = "Share event recorded", body = ApiResponse<RecordShareResponse>),
        (status = 404, description = "Property not found"),
        (status = 422, description = "Invalid share channel")
    )
)]
pub async fn record_share(
    State(state): State<AppState>,
    OptionalAuthUser(viewer): OptionalAuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<RecordShareRequest>,
) -> AppResult<Json<ApiResponse<RecordShareResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let viewer_id = viewer.map(|u| u.id);
    let data = property_service::record_share(&state.pool, id, viewer_id, &req.channel).await?;
    Ok(Json(ApiResponse::new(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/{id_or_slug}/price-history",
    tag = "Properties",
    params(("id_or_slug" = String, Path, description = "Property UUID or slug")),
    responses(
        (status = 200, description = "Chronological property price history", body = ApiResponse<Vec<crate::models::market::PriceHistoryPoint>>),
        (status = 404, description = "Property not found")
    )
)]
pub async fn price_history(
    State(state): State<AppState>,
    Path(id_or_slug): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<crate::models::market::PriceHistoryPoint>>>> {
    let items = property_service::get_price_history(&state.pool, &id_or_slug).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/properties/{id_or_slug}/similar",
    tag = "Properties",
    params(
        ("id_or_slug" = String, Path, description = "Property UUID or slug"),
        crate::dto::property::SimilarPropertiesQuery
    ),
    responses(
        (status = 200, description = "Similar listings by intent, province, type, and price proximity", body = ApiResponse<Vec<PropertyDto>>),
        (status = 404, description = "Property not found")
    )
)]
pub async fn similar_properties(
    State(state): State<AppState>,
    OptionalAuthUser(viewer): OptionalAuthUser,
    Path(id_or_slug): Path<String>,
    Query(query): Query<crate::dto::property::SimilarPropertiesQuery>,
) -> AppResult<Json<ApiResponse<Vec<PropertyDto>>>> {
    let viewer_id = viewer.map(|u| u.id);
    let items = property_service::list_similar(
        &state.pool,
        &id_or_slug,
        viewer_id,
        query.limit.unwrap_or(4),
    )
    .await?;
    Ok(Json(ApiResponse::new(items)))
}
