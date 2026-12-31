use crate::dto::common::PaginatedResponse;
use crate::dto::property::FavoritesQuery;
use crate::error::{AppError, AppResult};
use crate::models::property::{PropertyDto, PropertyRow};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn list_favorites(
    pool: &PgPool,
    user_id: Uuid,
    query: FavoritesQuery,
) -> AppResult<PaginatedResponse<PropertyDto>> {
    let page = query.page.unwrap_or(1).clamp(1, 1000);
    let limit = query.limit.unwrap_or(12).clamp(1, 50);
    let offset = ((page - 1) as i64) * (limit as i64);

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM favorites f
        JOIN properties p ON p.id = f.property_id
        WHERE f.user_id = $1 AND (p.is_public OR p.owner_id = $1)
        "#,
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    let order = match query.sort.as_deref() {
        Some("price_asc") => "p.price ASC, f.created_at DESC",
        Some("price_desc") => "p.price DESC, f.created_at DESC",
        Some("name_asc") => "p.name ASC, f.created_at DESC",
        Some("name_desc") => "p.name DESC, f.created_at DESC",
        _ => "f.created_at DESC",
    };

    let sql = format!(
        r#"
        SELECT p.id, p.owner_id, p.slug, p.name, p.project_name, p.building, p.property_type,
               p.listing_intent, p.status, p.price, p.rent_deposit, p.min_lease_months,
               p.is_verified, p.is_featured, p.featured_until, p.virtual_tour_url, p.video_tour_url,
               p.last_price, p.property_size, p.family_size, p.bedrooms, p.bathrooms,
               p.floors, p.parking_spaces, p.year_built, p.detail, p.latitude, p.longitude,
               p.address, p.landmark, p.sub_district, p.district, p.province, p.zip_code,
               p.furniture, p.central_services, p.nearby_places, p.first_image, p.outside_images,
               p.inside_images, p.contact_email, u.display_name AS owner_name, p.view_count,
               p.share_count, p.review_status, p.review_note,
               TRUE AS is_favorite, p.created_at, p.updated_at
        FROM favorites f
        JOIN properties p ON p.id = f.property_id
        JOIN users u ON u.id = p.owner_id
        WHERE f.user_id = $1 AND (p.is_public OR p.owner_id = $1)
        ORDER BY {order}
        LIMIT $2 OFFSET $3
        "#
    );

    let rows: Vec<PropertyRow> = sqlx::query_as(&sql)
        .bind(user_id)
        .bind(limit as i64)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    Ok(PaginatedResponse::new(
        rows.into_iter().map(PropertyDto::from).collect(),
        page,
        limit,
        total,
    ))
}

pub async fn add_favorite(pool: &PgPool, user_id: Uuid, property_id: Uuid) -> AppResult<()> {
    let exists: Option<(bool, Uuid)> =
        sqlx::query_as("SELECT is_public, owner_id FROM properties WHERE id = $1")
            .bind(property_id)
            .fetch_optional(pool)
            .await?;

    let (is_public, owner_id) =
        exists.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if !is_public && owner_id != user_id {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    sqlx::query(
        "INSERT INTO favorites (user_id, property_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(property_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn remove_favorite(pool: &PgPool, user_id: Uuid, property_id: Uuid) -> AppResult<()> {
    sqlx::query("DELETE FROM favorites WHERE user_id = $1 AND property_id = $2")
        .bind(user_id)
        .bind(property_id)
        .execute(pool)
        .await?;
    Ok(())
}
