use crate::dto::common::ApiResponse;
use crate::dto::property::UploadImagesResponse;
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::property::ImageItem;
use crate::utils::upload::{sanitize_category, save_image_bytes};
use crate::AppState;
use axum::extract::{Multipart, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct UploadQuery {
    pub category: Option<String>,
}

#[utoipa::path(
    post,
    path = "/api/v1/uploads/images",
    tag = "Uploads",
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Images uploaded", body = ApiResponse<UploadImagesResponse>),
        (status = 400, description = "Invalid image file or count")
    )
)]
pub async fn upload_images(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(query): Query<UploadQuery>,
    mut multipart: Multipart,
) -> AppResult<(StatusCode, Json<ApiResponse<UploadImagesResponse>>)> {
    let category = sanitize_category(query.category.as_deref());
    let mut urls: Vec<ImageItem> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Invalid multipart payload: {e}")))?
    {
        if urls.len() >= 5 {
            return Err(AppError::BadRequest(
                "A maximum of 5 images can be uploaded per request".to_string(),
            ));
        }
        let bytes = field
            .bytes()
            .await
            .map_err(|e| AppError::BadRequest(format!("Failed to read file bytes: {e}")))?;
        if bytes.is_empty() {
            continue;
        }
        let saved = save_image_bytes(&state.config.upload_dir, category, &bytes).await?;
        urls.push(ImageItem {
            original: saved.original,
            thumbnail: saved.thumbnail,
        });
    }

    if urls.is_empty() {
        return Err(AppError::BadRequest(
            "Please upload at least one image file".to_string(),
        ));
    }

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(UploadImagesResponse { urls })),
    ))
}
