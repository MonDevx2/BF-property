use crate::dto::common::PaginatedResponse;
use crate::dto::property::{CreatePropertyRequest, MyPropertiesQuery, PropertyListQuery};
use crate::error::{AppError, AppResult};
use crate::models::property::{ImageItem, PropertyDto, PropertyRow};
use crate::utils::slug::generate_unique_slug;
use crate::utils::upload::remove_local_upload_if_owned;
use serde_json::json;
use sqlx::{PgPool, Postgres, QueryBuilder};
use std::path::Path;
use uuid::Uuid;

const BASE_SELECT: &str = r#"
SELECT p.id, p.owner_id, p.slug, p.name, p.project_name, p.building, p.property_type,
       p.status, p.price, p.property_size, p.family_size, p.bedrooms, p.bathrooms,
       p.floors, p.parking_spaces, p.year_built, p.detail, p.latitude, p.longitude,
       p.address, p.landmark, p.sub_district, p.district, p.province, p.zip_code,
       p.furniture, p.central_services, p.nearby_places, p.first_image, p.outside_images,
       p.inside_images, p.contact_email, u.display_name AS owner_name, p.view_count,
       CASE WHEN f.user_id IS NOT NULL THEN TRUE ELSE FALSE END AS is_favorite,
       p.created_at, p.updated_at
FROM properties p
JOIN users u ON u.id = p.owner_id
"#;

fn order_clause(sort: Option<&str>) -> &'static str {
    match sort.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("price_asc") => " ORDER BY p.price ASC, p.created_at DESC",
        Some("price_desc") => " ORDER BY p.price DESC, p.created_at DESC",
        Some("name_asc") => " ORDER BY p.name ASC, p.created_at DESC",
        Some("name_desc") => " ORDER BY p.name DESC, p.created_at DESC",
        Some("popular") => " ORDER BY p.view_count DESC, p.created_at DESC",
        _ => " ORDER BY p.created_at DESC",
    }
}

fn push_public_filters<'a>(qb: &mut QueryBuilder<'a, Postgres>, query: &'a PropertyListQuery) {
    qb.push(" WHERE p.status != 4");

    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        qb.push(" AND (p.name ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR p.province ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR p.district ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR p.sub_district ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR p.project_name ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR p.detail ILIKE ");
        qb.push_bind(pattern);
        qb.push(")");
    }
    if let Some(pt) = query.property_type.filter(|v| (1..=3).contains(v)) {
        qb.push(" AND p.property_type = ");
        qb.push_bind(pt);
    }
    if let Some(prov) = query.province.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND p.province = ");
        qb.push_bind(prov);
    }
    if let Some(min_p) = query.min_price {
        qb.push(" AND p.price >= ");
        qb.push_bind(min_p);
    }
    if let Some(max_p) = query.max_price {
        qb.push(" AND p.price <= ");
        qb.push_bind(max_p);
    }
    if let Some(min_s) = query.min_size {
        qb.push(" AND p.property_size >= ");
        qb.push_bind(min_s);
    }
    if let Some(max_s) = query.max_size {
        qb.push(" AND p.property_size <= ");
        qb.push_bind(max_s);
    }
    if let Some(fam) = query.family_size.filter(|v| (1..=3).contains(v)) {
        qb.push(" AND p.family_size = ");
        qb.push_bind(fam);
    }
    if let Some(beds) = query.bedrooms.filter(|&v| v > 0) {
        qb.push(" AND p.bedrooms >= ");
        qb.push_bind(beds);
    }
    if let Some(baths) = query.bathrooms.filter(|&v| v > 0) {
        qb.push(" AND p.bathrooms >= ");
        qb.push_bind(baths);
    }
    if let Some(park) = query.parking_spaces.filter(|&v| v > 0) {
        qb.push(" AND p.parking_spaces >= ");
        qb.push_bind(park);
    }
    if query.has_furniture == Some(true) {
        qb.push(" AND jsonb_array_length(p.furniture) > 0");
    }
}

pub async fn list_public(
    pool: &PgPool,
    query: PropertyListQuery,
    viewer_id: Option<Uuid>,
) -> AppResult<PaginatedResponse<PropertyDto>> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(12).clamp(1, 50);
    let offset = ((page - 1) as i64) * (limit as i64);

    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM properties p");
    push_public_filters(&mut count_qb, &query);
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut data_qb = QueryBuilder::<Postgres>::new(BASE_SELECT);
    data_qb.push(" LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = ");
    data_qb.push_bind(viewer_id);
    push_public_filters(&mut data_qb, &query);
    data_qb.push(order_clause(query.sort.as_deref()));
    data_qb.push(" LIMIT ");
    data_qb.push_bind(limit as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset);

    let rows: Vec<PropertyRow> = data_qb.build_query_as().fetch_all(pool).await?;
    let items = rows.into_iter().map(PropertyDto::from).collect();
    Ok(PaginatedResponse::new(items, page, limit, total))
}

pub async fn list_recommended(
    pool: &PgPool,
    limit: u32,
    viewer_id: Option<Uuid>,
) -> AppResult<Vec<PropertyDto>> {
    let lim = limit.clamp(1, 24) as i64;
    let sql = format!(
        "{BASE_SELECT} LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = $1 \
         WHERE p.status IN (1, 2) ORDER BY p.view_count DESC, p.created_at DESC LIMIT $2"
    );
    let rows: Vec<PropertyRow> = sqlx::query_as(&sql)
        .bind(viewer_id)
        .bind(lim)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(PropertyDto::from).collect())
}

pub async fn list_mine(
    pool: &PgPool,
    owner_id: Uuid,
    query: MyPropertiesQuery,
) -> AppResult<PaginatedResponse<PropertyDto>> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(12).clamp(1, 50);
    let offset = ((page - 1) as i64) * (limit as i64);

    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM properties p WHERE p.owner_id = ");
    count_qb.push_bind(owner_id);
    if let Some(status) = query.status.filter(|v| (1..=4).contains(v)) {
        count_qb.push(" AND p.status = ");
        count_qb.push_bind(status);
    }
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        count_qb.push(" AND p.name ILIKE ");
        count_qb.push_bind(format!("%{q}%"));
    }
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut data_qb = QueryBuilder::<Postgres>::new(BASE_SELECT);
    data_qb.push(" LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = ");
    data_qb.push_bind(owner_id);
    data_qb.push(" WHERE p.owner_id = ");
    data_qb.push_bind(owner_id);
    if let Some(status) = query.status.filter(|v| (1..=4).contains(v)) {
        data_qb.push(" AND p.status = ");
        data_qb.push_bind(status);
    }
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        data_qb.push(" AND p.name ILIKE ");
        data_qb.push_bind(format!("%{q}%"));
    }
    data_qb.push(order_clause(query.sort.as_deref()));
    data_qb.push(" LIMIT ");
    data_qb.push_bind(limit as i64);
    data_qb.push(" OFFSET ");
    data_qb.push_bind(offset);

    let rows: Vec<PropertyRow> = data_qb.build_query_as().fetch_all(pool).await?;
    Ok(PaginatedResponse::new(
        rows.into_iter().map(PropertyDto::from).collect(),
        page,
        limit,
        total,
    ))
}

async fn fetch_by_id_raw(
    pool: &PgPool,
    id: Uuid,
    viewer_id: Option<Uuid>,
) -> AppResult<PropertyRow> {
    let sql = format!(
        "{BASE_SELECT} LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = $1 WHERE p.id = $2"
    );
    sqlx::query_as(&sql)
        .bind(viewer_id)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Property not found".to_string()))
}

pub async fn get_by_id_or_slug(
    pool: &PgPool,
    id_or_slug: &str,
    viewer_id: Option<Uuid>,
) -> AppResult<PropertyDto> {
    let row: Option<PropertyRow> = if let Ok(uuid) = Uuid::parse_str(id_or_slug) {
        let sql = format!(
            "{BASE_SELECT} LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = $1 WHERE p.id = $2"
        );
        sqlx::query_as(&sql)
            .bind(viewer_id)
            .bind(uuid)
            .fetch_optional(pool)
            .await?
    } else {
        let sql = format!(
            "{BASE_SELECT} LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = $1 WHERE p.slug = $2"
        );
        sqlx::query_as(&sql)
            .bind(viewer_id)
            .bind(id_or_slug)
            .fetch_optional(pool)
            .await?
    };

    let mut row = row.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;

    let is_owner = viewer_id == Some(row.owner_id);
    if row.status == 4 && !is_owner {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    if !is_owner {
        sqlx::query("UPDATE properties SET view_count = view_count + 1 WHERE id = $1")
            .bind(row.id)
            .execute(pool)
            .await?;
        row.view_count += 1;
    }

    Ok(PropertyDto::from(row))
}

pub async fn create_property(
    pool: &PgPool,
    owner_id: Uuid,
    owner_email: &str,
    req: CreatePropertyRequest,
) -> AppResult<PropertyDto> {
    let slug = generate_unique_slug(&req.name);
    let outside = req.outside_images.unwrap_or_default();
    let inside = req.inside_images.unwrap_or_default();
    let first_image = req
        .first_image
        .filter(|s| !s.trim().is_empty())
        .or_else(|| outside.first().map(|i| i.original.clone()))
        .or_else(|| inside.first().map(|i| i.original.clone()));
    let contact_email = req
        .contact_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| owner_email.to_string());

    let (id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO properties (
            owner_id, slug, name, project_name, building, property_type, status, price,
            property_size, family_size, bedrooms, bathrooms, floors, parking_spaces,
            year_built, detail, latitude, longitude, address, landmark, sub_district,
            district, province, zip_code, furniture, central_services, nearby_places,
            first_image, outside_images, inside_images, contact_email
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8,
            $9, $10, $11, $12, $13, $14,
            $15, $16, $17, $18, $19, $20, $21,
            $22, $23, $24, $25, $26, $27,
            $28, $29, $30, $31
        )
        RETURNING id
        "#,
    )
    .bind(owner_id)
    .bind(&slug)
    .bind(req.name.trim())
    .bind(req.project_name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.building.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.property_type)
    .bind(req.status.unwrap_or(1))
    .bind(req.price)
    .bind(req.property_size)
    .bind(req.family_size.unwrap_or(1))
    .bind(req.bedrooms)
    .bind(req.bathrooms)
    .bind(req.floors.unwrap_or(1))
    .bind(req.parking_spaces.unwrap_or(0))
    .bind(req.year_built)
    .bind(req.detail.unwrap_or_default().trim().to_string())
    .bind(req.latitude.unwrap_or(13.750573))
    .bind(req.longitude.unwrap_or(100.498519))
    .bind(req.address.unwrap_or_default().trim().to_string())
    .bind(req.landmark.unwrap_or_default().trim().to_string())
    .bind(req.sub_district.unwrap_or_default().trim().to_string())
    .bind(req.district.unwrap_or_default().trim().to_string())
    .bind(req.province.trim())
    .bind(req.zip_code.unwrap_or_default().trim().to_string())
    .bind(json!(req.furniture.unwrap_or_default()))
    .bind(json!(req.central_services.unwrap_or_default()))
    .bind(json!(req.nearby_places.unwrap_or_default()))
    .bind(first_image)
    .bind(json!(outside))
    .bind(json!(inside))
    .bind(contact_email)
    .fetch_one(pool)
    .await?;

    let row = fetch_by_id_raw(pool, id, Some(owner_id)).await?;
    Ok(PropertyDto::from(row))
}

async fn ensure_owner(pool: &PgPool, id: Uuid, user_id: Uuid) -> AppResult<PropertyRow> {
    let row = fetch_by_id_raw(pool, id, Some(user_id)).await?;
    if row.owner_id != user_id {
        return Err(AppError::Forbidden(
            "You do not have permission to modify this property".to_string(),
        ));
    }
    Ok(row)
}

pub async fn update_property(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    req: CreatePropertyRequest,
) -> AppResult<PropertyDto> {
    let existing = ensure_owner(pool, id, user_id).await?;

    let outside = match req.outside_images {
        Some(list) => list,
        None => serde_json::from_value::<Vec<ImageItem>>(existing.outside_images).unwrap_or_default(),
    };
    let inside = match req.inside_images {
        Some(list) => list,
        None => serde_json::from_value::<Vec<ImageItem>>(existing.inside_images).unwrap_or_default(),
    };
    let first_image = req
        .first_image
        .filter(|s| !s.trim().is_empty())
        .or_else(|| outside.first().map(|i| i.original.clone()))
        .or_else(|| inside.first().map(|i| i.original.clone()))
        .or(existing.first_image);
    let contact_email = req
        .contact_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(existing.contact_email);

    sqlx::query(
        r#"
        UPDATE properties SET
            name = $1, project_name = $2, building = $3, property_type = $4,
            status = $5, price = $6, property_size = $7, family_size = $8,
            bedrooms = $9, bathrooms = $10, floors = $11, parking_spaces = $12,
            year_built = $13, detail = $14, latitude = $15, longitude = $16,
            address = $17, landmark = $18, sub_district = $19, district = $20,
            province = $21, zip_code = $22, furniture = $23, central_services = $24,
            nearby_places = $25, first_image = $26, outside_images = $27,
            inside_images = $28, contact_email = $29
        WHERE id = $30
        "#,
    )
    .bind(req.name.trim())
    .bind(req.project_name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.building.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.property_type)
    .bind(req.status.unwrap_or(existing.status))
    .bind(req.price)
    .bind(req.property_size)
    .bind(req.family_size.unwrap_or(existing.family_size))
    .bind(req.bedrooms)
    .bind(req.bathrooms)
    .bind(req.floors.unwrap_or(existing.floors))
    .bind(req.parking_spaces.unwrap_or(existing.parking_spaces))
    .bind(req.year_built.or(existing.year_built))
    .bind(req.detail.unwrap_or(existing.detail).trim().to_string())
    .bind(req.latitude.unwrap_or(existing.latitude))
    .bind(req.longitude.unwrap_or(existing.longitude))
    .bind(req.address.unwrap_or(existing.address).trim().to_string())
    .bind(req.landmark.unwrap_or(existing.landmark).trim().to_string())
    .bind(req.sub_district.unwrap_or(existing.sub_district).trim().to_string())
    .bind(req.district.unwrap_or(existing.district).trim().to_string())
    .bind(req.province.trim())
    .bind(req.zip_code.unwrap_or(existing.zip_code).trim().to_string())
    .bind(req.furniture.map(|f| json!(f)).unwrap_or(existing.furniture))
    .bind(
        req.central_services
            .map(|c| json!(c))
            .unwrap_or(existing.central_services),
    )
    .bind(
        req.nearby_places
            .map(|n| json!(n))
            .unwrap_or(existing.nearby_places),
    )
    .bind(first_image)
    .bind(json!(outside))
    .bind(json!(inside))
    .bind(contact_email)
    .bind(id)
    .execute(pool)
    .await?;

    let updated = fetch_by_id_raw(pool, id, Some(user_id)).await?;
    Ok(PropertyDto::from(updated))
}

pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    status: i16,
) -> AppResult<PropertyDto> {
    ensure_owner(pool, id, user_id).await?;
    sqlx::query("UPDATE properties SET status = $1 WHERE id = $2")
        .bind(status)
        .bind(id)
        .execute(pool)
        .await?;
    let updated = fetch_by_id_raw(pool, id, Some(user_id)).await?;
    Ok(PropertyDto::from(updated))
}

pub async fn delete_property(
    pool: &PgPool,
    upload_dir: &Path,
    id: Uuid,
    user_id: Uuid,
) -> AppResult<()> {
    let existing = ensure_owner(pool, id, user_id).await?;
    let outside: Vec<ImageItem> = serde_json::from_value(existing.outside_images).unwrap_or_default();
    let inside: Vec<ImageItem> = serde_json::from_value(existing.inside_images).unwrap_or_default();

    sqlx::query("DELETE FROM properties WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    for img in outside.into_iter().chain(inside) {
        remove_local_upload_if_owned(upload_dir, &img.original).await;
    }
    Ok(())
}
