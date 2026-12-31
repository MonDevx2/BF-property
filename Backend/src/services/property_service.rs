use crate::dto::common::PaginatedResponse;
use crate::dto::property::{
    normalize_listing_intent, CreatePropertyRequest, MyPropertiesQuery, OwnerAnalyticsResponse,
    PropertyAnalyticsItem, PropertyListQuery, RecordShareResponse, SitemapItem,
};
use crate::error::{AppError, AppResult};
use crate::models::property::{ImageItem, PropertyDto, PropertyRow};
use crate::models::role;
use crate::services::notification_service;
use crate::utils::mailer::Mailer;
use crate::utils::slug::generate_unique_slug;
use crate::utils::upload::{is_safe_image_url, remove_local_upload_if_owned};
use serde_json::json;
use sqlx::{PgPool, Postgres, QueryBuilder, Transaction};
use std::path::Path;
use uuid::Uuid;

const STATUS_SOLD: i16 = 3;

const BASE_SELECT: &str = r#"
SELECT p.id, p.owner_id, p.slug, p.name, p.project_name, p.building, p.property_type,
       p.listing_intent, p.status, p.price, p.rent_deposit, p.min_lease_months,
       p.is_verified, p.is_featured, p.featured_until, p.virtual_tour_url, p.video_tour_url,
       p.last_price, p.property_size, p.family_size, p.bedrooms, p.bathrooms,
       p.floors, p.parking_spaces, p.year_built, p.detail, p.latitude, p.longitude,
       p.address, p.landmark, p.sub_district, p.district, p.province, p.zip_code,
       p.furniture, p.central_services, p.nearby_places, p.first_image, p.outside_images,
       p.inside_images, p.contact_email, u.display_name AS owner_name, p.view_count,
       p.share_count, p.review_status, p.review_note, p.asked_at,
       CASE WHEN f.user_id IS NOT NULL THEN TRUE ELSE FALSE END AS is_favorite,
       p.created_at, p.updated_at
FROM properties p
JOIN users u ON u.id = p.owner_id
"#;

pub(crate) fn escape_like_pattern(raw: &str) -> String {
    let trimmed: String = raw.trim().chars().take(120).collect();
    let escaped = trimmed
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

fn validate_property_payload(req: &CreatePropertyRequest) -> AppResult<()> {
    if let Some(ref first) = req.first_image {
        if !first.trim().is_empty() && !is_safe_image_url(first) {
            return Err(AppError::Validation(
                "Invalid first_image URL".to_string(),
                None,
            ));
        }
    }
    if let Some(ref tour) = req.virtual_tour_url {
        if !tour.trim().is_empty() && !crate::utils::upload::is_safe_tour_url(tour) {
            return Err(AppError::Validation(
                "virtual_tour_url must be a valid https:// URL".to_string(),
                None,
            ));
        }
    }
    if let Some(ref video) = req.video_tour_url {
        if !video.trim().is_empty() && !crate::utils::upload::is_safe_tour_url(video) {
            return Err(AppError::Validation(
                "video_tour_url must be a valid https:// URL".to_string(),
                None,
            ));
        }
    }
    for (field, list) in [
        ("outside_images", req.outside_images.as_deref()),
        ("inside_images", req.inside_images.as_deref()),
    ] {
        if let Some(items) = list {
            if items.len() > 20 {
                return Err(AppError::Validation(
                    format!("{field} must not exceed 20 images"),
                    None,
                ));
            }
            for item in items {
                if !is_safe_image_url(&item.original) || !is_safe_image_url(&item.thumbnail) {
                    return Err(AppError::Validation(
                        format!("Invalid image URL in {field}"),
                        None,
                    ));
                }
            }
        }
    }
    if let Some(ref f) = req.furniture {
        if f.len() > 50 || f.iter().any(|s| s.chars().count() > 120) {
            return Err(AppError::Validation(
                "furniture must have at most 50 items (120 chars each)".to_string(),
                None,
            ));
        }
    }
    if let Some(ref c) = req.central_services {
        if c.len() > 50 || c.iter().any(|s| s.chars().count() > 120) {
            return Err(AppError::Validation(
                "central_services must have at most 50 items (120 chars each)".to_string(),
                None,
            ));
        }
    }
    if let Some(ref n) = req.nearby_places {
        if n.len() > 30 || n.iter().any(|p| p.name.chars().count() > 120) {
            return Err(AppError::Validation(
                "nearby_places must have at most 30 items (120 chars each)".to_string(),
                None,
            ));
        }
    }
    Ok(())
}

fn order_clause(sort: Option<&str>) -> &'static str {
    match sort.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("price_asc") => " ORDER BY p.price ASC, p.created_at DESC",
        Some("price_desc") => " ORDER BY p.price DESC, p.created_at DESC",
        Some("name_asc") => " ORDER BY p.name ASC, p.created_at DESC",
        Some("name_desc") => " ORDER BY p.name DESC, p.created_at DESC",
        Some("popular") => " ORDER BY CASE WHEN p.is_featured AND (p.featured_until IS NULL OR p.featured_until > NOW()) THEN 1 ELSE 0 END DESC, p.view_count DESC, p.created_at DESC",
        _ => " ORDER BY CASE WHEN p.is_featured AND (p.featured_until IS NULL OR p.featured_until > NOW()) THEN 1 ELSE 0 END DESC, p.created_at DESC",
    }
}

fn push_public_filters<'a>(qb: &mut QueryBuilder<'a, Postgres>, query: &'a PropertyListQuery) {
    qb.push(" WHERE p.is_public");

    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = escape_like_pattern(q);
        qb.push(" AND (p.name ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" ESCAPE '\\' OR p.province ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" ESCAPE '\\' OR p.district ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" ESCAPE '\\' OR p.sub_district ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" ESCAPE '\\' OR p.project_name ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" ESCAPE '\\' OR p.detail ILIKE ");
        qb.push_bind(pattern);
        qb.push(" ESCAPE '\\')");
    }
    if let Some(pt) = query.property_type.filter(|v| (1..=3).contains(v)) {
        qb.push(" AND p.property_type = ");
        qb.push_bind(pt);
    }
    if let Some(intent) = query
        .listing_intent
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s == "sale" || s == "rent")
    {
        qb.push(" AND p.listing_intent = ");
        qb.push_bind(intent);
    }
    if query.verified_only == Some(true) {
        qb.push(" AND p.is_verified = TRUE");
    }
    if query.featured_only == Some(true) {
        qb.push(" AND p.is_featured = TRUE AND (p.featured_until IS NULL OR p.featured_until > NOW())");
    }
    if let Some(prov) = query
        .province
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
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
    if let Some(min_lat) = query.min_lat {
        qb.push(" AND p.latitude >= ");
        qb.push_bind(min_lat);
    }
    if let Some(max_lat) = query.max_lat {
        qb.push(" AND p.latitude <= ");
        qb.push_bind(max_lat);
    }
    if let Some(min_lng) = query.min_lng {
        qb.push(" AND p.longitude >= ");
        qb.push_bind(min_lng);
    }
    if let Some(max_lng) = query.max_lng {
        qb.push(" AND p.longitude <= ");
        qb.push_bind(max_lng);
    }

    let radial_target: Option<(f64, f64, f64)> = if let Some(code) = query
        .transit_station
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some(station) = crate::models::transit::find_transit_station(code) {
            let radius = query.radius_km.unwrap_or(1.5).clamp(0.1, 50.0);
            Some((station.latitude, station.longitude, radius))
        } else {
            qb.push(" AND FALSE");
            None
        }
    } else if let (Some(c_lat), Some(c_lng)) = (query.center_lat, query.center_lng) {
        if c_lat.is_finite() && c_lng.is_finite() && (-90.0..=90.0).contains(&c_lat) && (-180.0..=180.0).contains(&c_lng) {
            let radius = query.radius_km.unwrap_or(5.0).clamp(0.1, 50.0);
            Some((c_lat, c_lng, radius))
        } else {
            None
        }
    } else {
        None
    };

    if let Some((c_lat, c_lng, radius_km)) = radial_target {
        let lat_delta = radius_km / 111.0;
        let cos_lat = c_lat.to_radians().cos().abs().max(0.01);
        let lng_delta = radius_km / (111.0 * cos_lat);
        qb.push(" AND p.latitude BETWEEN ");
        qb.push_bind(c_lat - lat_delta);
        qb.push(" AND ");
        qb.push_bind(c_lat + lat_delta);
        qb.push(" AND p.longitude BETWEEN ");
        qb.push_bind(c_lng - lng_delta);
        qb.push(" AND ");
        qb.push_bind(c_lng + lng_delta);
        qb.push(" AND (6371.0 * ACOS(LEAST(1.0, GREATEST(-1.0, COS(RADIANS(");
        qb.push_bind(c_lat);
        qb.push(")) * COS(RADIANS(p.latitude)) * COS(RADIANS(p.longitude) - RADIANS(");
        qb.push_bind(c_lng);
        qb.push(")) + SIN(RADIANS(");
        qb.push_bind(c_lat);
        qb.push(")) * SIN(RADIANS(p.latitude)))))) <= ");
        qb.push_bind(radius_km);
    }
}

pub async fn list_public(
    pool: &PgPool,
    query: PropertyListQuery,
    viewer_id: Option<Uuid>,
) -> AppResult<PaginatedResponse<PropertyDto>> {
    let page = query.page.unwrap_or(1).clamp(1, 1000);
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
         WHERE p.is_public AND p.status IN (1, 2) ORDER BY p.view_count DESC, p.created_at DESC LIMIT $2"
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
    let page = query.page.unwrap_or(1).clamp(1, 1000);
    let limit = query.limit.unwrap_or(12).clamp(1, 50);
    let offset = ((page - 1) as i64) * (limit as i64);

    let mut count_qb =
        QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM properties p WHERE p.owner_id = ");
    count_qb.push_bind(owner_id);
    if let Some(status) = query.status.filter(|v| (1..=4).contains(v)) {
        count_qb.push(" AND p.status = ");
        count_qb.push_bind(status);
    }
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        count_qb.push(" AND p.name ILIKE ");
        count_qb.push_bind(escape_like_pattern(q));
        count_qb.push(" ESCAPE '\\'");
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
        data_qb.push_bind(escape_like_pattern(q));
        data_qb.push(" ESCAPE '\\'");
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

pub async fn get_owner_analytics(
    pool: &PgPool,
    owner_id: Uuid,
) -> AppResult<OwnerAnalyticsResponse> {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        slug: String,
        name: String,
        listing_intent: String,
        status: i16,
        is_verified: bool,
        price: i64,
        view_count: i64,
        share_count: i64,
        favorite_count: i64,
        inquiry_count: i64,
        pending_appointments: i64,
    }

    let rows: Vec<Row> = sqlx::query_as(
        r#"
        SELECT
            p.id, p.slug, p.name, p.listing_intent, p.status, p.is_verified,
            p.price, p.view_count, p.share_count,
            COALESCE((SELECT COUNT(*) FROM favorites f WHERE f.property_id = p.id), 0) AS favorite_count,
            COALESCE((SELECT COUNT(*) FROM contact_inquiries ci WHERE ci.property_id = p.id), 0) AS inquiry_count,
            COALESCE((SELECT COUNT(*) FROM contact_inquiries ci WHERE ci.property_id = p.id AND ci.appointment_status = 'pending' AND ci.preferred_date IS NOT NULL), 0) AS pending_appointments
        FROM properties p
        WHERE p.owner_id = $1
        ORDER BY p.view_count DESC, p.created_at DESC
        "#,
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    let mut total_views = 0i64;
    let mut total_shares = 0i64;
    let mut total_favorites = 0i64;
    let mut total_inquiries = 0i64;
    let mut pending_appointments = 0i64;
    let mut verified_listings = 0i64;
    let total_listings = rows.len() as i64;

    let properties = rows
        .into_iter()
        .map(|r| {
            total_views += r.view_count;
            total_shares += r.share_count;
            total_favorites += r.favorite_count;
            total_inquiries += r.inquiry_count;
            pending_appointments += r.pending_appointments;
            if r.is_verified {
                verified_listings += 1;
            }
            PropertyAnalyticsItem {
                id: r.id,
                slug: r.slug,
                name: r.name,
                listing_intent: r.listing_intent,
                status: r.status,
                is_verified: r.is_verified,
                price: r.price,
                view_count: r.view_count,
                share_count: r.share_count,
                favorite_count: r.favorite_count,
                inquiry_count: r.inquiry_count,
                pending_appointments: r.pending_appointments,
            }
        })
        .collect();

    Ok(OwnerAnalyticsResponse {
        total_listings,
        verified_listings,
        total_views,
        total_shares,
        total_favorites,
        total_inquiries,
        pending_appointments,
        properties,
    })
}

const ALLOWED_SHARE_CHANNELS: &[&str] = &[
    "facebook",
    "line",
    "x",
    "whatsapp",
    "telegram",
    "copy_link",
    "copy_caption",
    "download_card",
    "native",
];

pub async fn record_share(
    pool: &PgPool,
    property_id: Uuid,
    user_id: Option<Uuid>,
    channel: &str,
) -> AppResult<RecordShareResponse> {
    let norm = channel.trim().to_ascii_lowercase();
    if !ALLOWED_SHARE_CHANNELS.contains(&norm.as_str()) {
        return Err(AppError::Validation(
            format!("Unsupported share channel '{norm}'"),
            None,
        ));
    }

    let updated: Option<(i64,)> = sqlx::query_as(
        "UPDATE properties SET share_count = share_count + 1 WHERE id = $1 AND is_public RETURNING share_count",
    )
    .bind(property_id)
    .fetch_optional(pool)
    .await?;

    let (share_count,) =
        updated.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;

    sqlx::query(
        "INSERT INTO property_shares (property_id, user_id, channel) VALUES ($1, $2, $3)",
    )
    .bind(property_id)
    .bind(user_id)
    .bind(&norm)
    .execute(pool)
    .await?;

    Ok(RecordShareResponse {
        property_id,
        share_count,
        channel: norm,
    })
}

pub(crate) async fn fetch_by_id_raw(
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
    viewer_is_staff: bool,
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
    let is_public = row.status != 4 && row.review_status == "approved";
    // Staff open a listing here to review it. A private listing stays the owner's alone.
    let staff_preview = viewer_is_staff && row.status != 4;
    if !is_public && !is_owner && !staff_preview {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    if is_public && !is_owner {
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
    mailer: &Mailer,
    owner_id: Uuid,
    owner_email: &str,
    owner_role: &str,
    listing_review: bool,
    req: CreatePropertyRequest,
) -> AppResult<PropertyDto> {
    validate_property_payload(&req)?;

    let slug = generate_unique_slug(&req.name);
    let intent = normalize_listing_intent(req.listing_intent.as_deref());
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
    let rent_deposit = if intent == "rent" {
        req.rent_deposit
    } else {
        None
    };
    let min_lease_months = if intent == "rent" {
        req.min_lease_months
    } else {
        None
    };

    let review_status = if listing_review && owner_role != role::ADMIN {
        "pending"
    } else {
        "approved"
    };

    let mut tx = pool.begin().await?;
    if req.status != Some(STATUS_SOLD) {
        ensure_listing_slot(&mut tx, owner_id).await?;
    }
    let (id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO properties (
            owner_id, slug, name, project_name, building, property_type, listing_intent,
            status, price, rent_deposit, min_lease_months,
            property_size, family_size, bedrooms, bathrooms, floors, parking_spaces,
            year_built, detail, latitude, longitude, address, landmark, sub_district,
            district, province, zip_code, furniture, central_services, nearby_places,
            first_image, outside_images, inside_images, virtual_tour_url, video_tour_url, contact_email,
            review_status
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7,
            $8, $9, $10, $11,
            $12, $13, $14, $15, $16, $17,
            $18, $19, $20, $21, $22, $23, $24,
            $25, $26, $27, $28, $29, $30,
            $31, $32, $33, $34, $35, $36, $37
        )
        RETURNING id
        "#,
    )
    .bind(owner_id)
    .bind(&slug)
    .bind(req.name.trim())
    .bind(
        req.project_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(
        req.building
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(req.property_type)
    .bind(intent)
    .bind(req.status.unwrap_or(1))
    .bind(req.price)
    .bind(rent_deposit)
    .bind(min_lease_months)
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
    .bind(
        req.virtual_tour_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(
        req.video_tour_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(contact_email)
    .bind(review_status)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    if req.price > 0 {
        let _ = sqlx::query(
            "INSERT INTO property_price_history (property_id, price, note) VALUES ($1, $2, $3)",
        )
        .bind(id)
        .bind(req.price)
        .bind("ราคาเริ่มต้นประกาศ")
        .execute(pool)
        .await;
    }

    let row = fetch_by_id_raw(pool, id, Some(owner_id)).await?;
    let dto = PropertyDto::from(row);

    announce_once_public(pool, mailer, &dto).await;

    Ok(dto)
}

/// One sitemap file holds 50,000 addresses at most, and the web adds a few of its own
pub async fn sitemap(pool: &PgPool) -> AppResult<Vec<SitemapItem>> {
    let items = sqlx::query_as(
        "SELECT slug, submitted_at AS updated_at FROM properties WHERE is_public
         ORDER BY submitted_at DESC LIMIT 49000",
    )
    .fetch_all(pool)
    .await?;
    Ok(items)
}

/// Tells people whose saved search matches, once, when a listing is public for the first time.
pub async fn announce_once_public(pool: &PgPool, mailer: &Mailer, dto: &PropertyDto) {
    let first: Result<Option<(Uuid,)>, _> = sqlx::query_as(
        "UPDATE properties SET announced_at = NOW() WHERE id = $1 AND is_public AND announced_at IS NULL RETURNING id",
    )
    .bind(dto.id)
    .fetch_optional(pool)
    .await;
    if matches!(first, Ok(Some(_))) {
        notification_service::notify_matching_saved_searches(pool, mailer, dto).await;
    }
}

/// Locks the owner's row, so that two requests cannot both take the last slot.
async fn ensure_listing_slot(tx: &mut Transaction<'_, Postgres>, owner_id: Uuid) -> AppResult<()> {
    let (owner_role,): (String,) = sqlx::query_as("SELECT role FROM users WHERE id = $1 FOR UPDATE")
        .bind(owner_id)
        .fetch_one(&mut **tx)
        .await?;
    let Some(limit) = role::listing_limit(&owner_role) else {
        return Ok(());
    };
    let used: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM properties WHERE owner_id = $1 AND status <> $2")
            .bind(owner_id)
            .bind(STATUS_SOLD)
            .fetch_one(&mut **tx)
            .await?;
    if used >= limit {
        return Err(AppError::BadRequest(format!(
            "Your account can have {limit} open listings. Mark one as sold or delete it first."
        )));
    }
    Ok(())
}

pub(crate) async fn ensure_owner(pool: &PgPool, id: Uuid, user_id: Uuid) -> AppResult<PropertyRow> {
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
    mailer: &Mailer,
    id: Uuid,
    user_id: Uuid,
    user_role: &str,
    listing_review: bool,
    req: CreatePropertyRequest,
) -> AppResult<PropertyDto> {
    validate_property_payload(&req)?;

    let existing = ensure_owner(pool, id, user_id).await?;
    let old_price = existing.price;
    let new_intent = match req.listing_intent.as_deref() {
        Some(raw) => normalize_listing_intent(Some(raw)).to_string(),
        None => existing.listing_intent.clone(),
    };
    let rent_deposit = if new_intent == "rent" {
        req.rent_deposit.or(existing.rent_deposit)
    } else {
        None
    };
    let min_lease_months = if new_intent == "rent" {
        req.min_lease_months.or(existing.min_lease_months)
    } else {
        None
    };
    let price_dropped = req.price < old_price;
    let next_last_price = if price_dropped {
        Some(old_price)
    } else {
        existing.last_price
    };

    let outside = match req.outside_images {
        Some(list) => list,
        None => {
            serde_json::from_value::<Vec<ImageItem>>(existing.outside_images).unwrap_or_default()
        }
    };
    let inside = match req.inside_images {
        Some(list) => list,
        None => {
            serde_json::from_value::<Vec<ImageItem>>(existing.inside_images).unwrap_or_default()
        }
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
    let virtual_tour_url = match req.virtual_tour_url {
        Some(raw) => {
            let t = raw.trim().to_string();
            if t.is_empty() { None } else { Some(t) }
        }
        None => existing.virtual_tour_url,
    };
    let video_tour_url = match req.video_tour_url {
        Some(raw) => {
            let t = raw.trim().to_string();
            if t.is_empty() { None } else { Some(t) }
        }
        None => existing.video_tour_url,
    };

    // Agents had their documents checked, so their edits stay live. A member's edit of the facts,
    // or a price change of more than 30%, goes back to the queue.
    let recheck_edits = listing_review && !role::is_professional(user_role);

    let mut tx = pool.begin().await?;
    if existing.status == STATUS_SOLD && req.status.is_some_and(|s| s != STATUS_SOLD) {
        ensure_listing_slot(&mut tx, user_id).await?;
    }
    // Columns hold the old values here, so this is true when no checked fact changes.
    const SAME_FACTS: &str = r#"(
                name = $1 AND property_type = $4 AND listing_intent = $5
                AND project_name IS NOT DISTINCT FROM $2 AND building IS NOT DISTINCT FROM $3
                AND property_size = $11 AND bedrooms = $13 AND bathrooms = $14
                AND detail = $18 AND latitude = $19 AND longitude = $20
                AND address = $21 AND sub_district = $23 AND district = $24 AND province = $25
                AND first_image IS NOT DISTINCT FROM $30
                AND outside_images = $31 AND inside_images = $32
                AND virtual_tour_url IS NOT DISTINCT FROM $33
                AND video_tour_url IS NOT DISTINCT FROM $34
                AND contact_email = $35)"#;
    let sql = format!(
        r#"
        UPDATE properties SET
            name = $1, project_name = $2, building = $3, property_type = $4,
            listing_intent = $5, status = $6, price = $7, rent_deposit = $8,
            min_lease_months = $9, last_price = $10, property_size = $11, family_size = $12,
            bedrooms = $13, bathrooms = $14, floors = $15, parking_spaces = $16,
            year_built = $17, detail = $18, latitude = $19, longitude = $20,
            address = $21, landmark = $22, sub_district = $23, district = $24,
            province = $25, zip_code = $26, furniture = $27, central_services = $28,
            nearby_places = $29, first_image = $30, outside_images = $31,
            inside_images = $32, virtual_tour_url = $33, video_tour_url = $34, contact_email = $35,
            -- The badge covers what staff checked, so any change to those facts removes it.
            is_verified = is_verified AND {SAME_FACTS},
            review_status = CASE
                WHEN review_status = 'rejected' THEN 'pending'
                WHEN review_status = 'approved' AND $37
                     AND (NOT {SAME_FACTS} OR ABS($7 - price) > price * 0.3) THEN 'pending'
                ELSE review_status
            END,
            review_note = NULL, confirmed_at = NOW(), asked_at = NULL,
            -- An approval names the version it read, and this makes an older one stale
            submitted_at = NOW()
        WHERE id = $36
        "#
    );
    sqlx::query(&sql)
    .bind(req.name.trim())
    .bind(
        req.project_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(
        req.building
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(req.property_type)
    .bind(&new_intent)
    .bind(req.status.unwrap_or(existing.status))
    .bind(req.price)
    .bind(rent_deposit)
    .bind(min_lease_months)
    .bind(next_last_price)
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
    .bind(
        req.sub_district
            .unwrap_or(existing.sub_district)
            .trim()
            .to_string(),
    )
    .bind(req.district.unwrap_or(existing.district).trim().to_string())
    .bind(req.province.trim())
    .bind(req.zip_code.unwrap_or(existing.zip_code).trim().to_string())
    .bind(
        req.furniture
            .map(|f| json!(f))
            .unwrap_or(existing.furniture),
    )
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
    .bind(virtual_tour_url)
    .bind(video_tour_url)
    .bind(contact_email)
    .bind(id)
    .bind(recheck_edits)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    if req.price != old_price && req.price > 0 {
        let note = if price_dropped {
            "ปรับลดราคา"
        } else {
            "ปรับขึ้นราคา"
        };
        let _ = sqlx::query(
            "INSERT INTO property_price_history (property_id, price, note) VALUES ($1, $2, $3)",
        )
        .bind(id)
        .bind(req.price)
        .bind(note)
        .execute(pool)
        .await;
    }

    let updated = fetch_by_id_raw(pool, id, Some(user_id)).await?;
    let dto = PropertyDto::from(updated);
    announce_once_public(pool, mailer, &dto).await;
    if price_dropped && dto.is_public() {
        notification_service::notify_price_drop(pool, mailer, &dto, old_price).await;
    }
    Ok(dto)
}

pub async fn get_price_history(
    pool: &PgPool,
    id_or_slug: &str,
) -> AppResult<Vec<crate::models::market::PriceHistoryPoint>> {
    let target_id: Option<Uuid> = if let Ok(uuid) = Uuid::parse_str(id_or_slug) {
        sqlx::query_scalar("SELECT id FROM properties WHERE id = $1 AND is_public")
            .bind(uuid)
            .fetch_optional(pool)
            .await?
    } else {
        sqlx::query_scalar("SELECT id FROM properties WHERE slug = $1 AND is_public")
            .bind(id_or_slug)
            .fetch_optional(pool)
            .await?
    };

    let property_id =
        target_id.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;

    let items: Vec<crate::models::market::PriceHistoryPoint> = sqlx::query_as(
        r#"
        SELECT id, property_id, price, note, recorded_at
        FROM property_price_history
        WHERE property_id = $1
        ORDER BY recorded_at ASC
        LIMIT 100
        "#,
    )
    .bind(property_id)
    .fetch_all(pool)
    .await?;

    Ok(items)
}

pub async fn list_similar(
    pool: &PgPool,
    id_or_slug: &str,
    viewer_id: Option<Uuid>,
    limit: u32,
) -> AppResult<Vec<PropertyDto>> {
    #[derive(sqlx::FromRow)]
    struct TargetMeta {
        id: Uuid,
        listing_intent: String,
        property_type: i16,
        province: String,
        price: i64,
    }

    let target: Option<TargetMeta> = if let Ok(uuid) = Uuid::parse_str(id_or_slug) {
        sqlx::query_as(
            "SELECT id, listing_intent, property_type, province, price FROM properties WHERE id = $1 AND is_public",
        )
        .bind(uuid)
        .fetch_optional(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, listing_intent, property_type, province, price FROM properties WHERE slug = $1 AND is_public",
        )
        .bind(id_or_slug)
        .fetch_optional(pool)
        .await?
    };

    let t = target.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    let lim = limit.clamp(1, 8) as i64;

    let sql = format!(
        r#"{BASE_SELECT} LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = $1
        WHERE p.id <> $2
          AND p.is_public AND p.status IN (1, 2)
          AND p.listing_intent = $3
        ORDER BY
            CASE WHEN p.province = $4 THEN 0 ELSE 1 END ASC,
            CASE WHEN p.property_type = $5 THEN 0 ELSE 1 END ASC,
            ABS(p.price - $6) ASC,
            p.created_at DESC
        LIMIT $7"#
    );

    let rows: Vec<PropertyRow> = sqlx::query_as(&sql)
        .bind(viewer_id)
        .bind(t.id)
        .bind(&t.listing_intent)
        .bind(&t.province)
        .bind(t.property_type)
        .bind(t.price)
        .bind(lim)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(PropertyDto::from).collect())
}

pub async fn boost_property_owner(
    pool: &PgPool,
    id: Uuid,
    user_id: Uuid,
    user_role: &str,
    enable: bool,
    days: Option<i64>,
    is_paid: bool,
) -> AppResult<PropertyDto> {
    let existing = ensure_owner(pool, id, user_id).await?;
    if is_paid && user_role != role::ADMIN {
        return Err(AppError::Conflict(
            "Boosts are paid here. Order one instead.".to_string(),
        ));
    }
    if !enable {
        sqlx::query("UPDATE properties SET is_featured = FALSE, featured_until = NULL WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;
    } else {
        role::require_professional(user_role)?;
        if existing.status == 4 || existing.review_status != "approved" {
            return Err(AppError::BadRequest(
                "Only published listings can be featured".to_string(),
            ));
        }
        if user_role != role::ADMIN {
            let active_count: i64 = sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM properties
                WHERE owner_id = $1 AND id != $2 AND is_featured = TRUE
                  AND (featured_until IS NULL OR featured_until > NOW())
                "#,
            )
            .bind(user_id)
            .bind(id)
            .fetch_one(pool)
            .await?;
            if active_count >= 2 {
                return Err(AppError::BadRequest(
                    "Maximum of 2 active featured listings allowed per owner".to_string(),
                ));
            }
        }
        let d = days.unwrap_or(7).clamp(1, if user_role == role::ADMIN { 365 } else { 7 });
        let until = chrono::Utc::now() + chrono::Duration::days(d);
        sqlx::query("UPDATE properties SET is_featured = TRUE, featured_until = $1 WHERE id = $2")
            .bind(until)
            .bind(id)
            .execute(pool)
            .await?;
    }
    let updated = fetch_by_id_raw(pool, id, Some(user_id)).await?;
    Ok(PropertyDto::from(updated))
}

pub async fn update_status(
    pool: &PgPool,
    mailer: &Mailer,
    id: Uuid,
    user_id: Uuid,
    status: i16,
) -> AppResult<PropertyDto> {
    let existing = ensure_owner(pool, id, user_id).await?;
    let mut tx = pool.begin().await?;
    if existing.status == STATUS_SOLD && status != STATUS_SOLD {
        ensure_listing_slot(&mut tx, user_id).await?;
    }
    sqlx::query("UPDATE properties SET status = $1, confirmed_at = NOW(), asked_at = NULL WHERE id = $2")
        .bind(status)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    let dto = PropertyDto::from(fetch_by_id_raw(pool, id, Some(user_id)).await?);
    announce_once_public(pool, mailer, &dto).await;
    Ok(dto)
}

pub async fn delete_property(
    pool: &PgPool,
    upload_dir: &Path,
    id: Uuid,
    user_id: Uuid,
) -> AppResult<()> {
    let existing = ensure_owner(pool, id, user_id).await?;
    delete_property_row_and_files(pool, upload_dir, existing).await
}

pub async fn force_delete_property(pool: &PgPool, upload_dir: &Path, id: Uuid) -> AppResult<()> {
    let existing = fetch_by_id_raw(pool, id, None).await?;
    delete_property_row_and_files(pool, upload_dir, existing).await
}

async fn is_upload_still_referenced(pool: &PgPool, url: &str) -> bool {
    let referenced: Result<bool, _> = sqlx::query_scalar(
        r#"
        SELECT EXISTS(
            SELECT 1 FROM properties
            WHERE first_image = $1
               OR EXISTS (
                   SELECT 1 FROM jsonb_array_elements(outside_images) elem
                   WHERE elem->>'original' = $1 OR elem->>'thumbnail' = $1
               )
               OR EXISTS (
                   SELECT 1 FROM jsonb_array_elements(inside_images) elem
                   WHERE elem->>'original' = $1 OR elem->>'thumbnail' = $1
               )
        ) OR EXISTS(
            SELECT 1 FROM users WHERE photo_url = $1
        )
        "#,
    )
    .bind(url)
    .fetch_one(pool)
    .await;
    // Fail safe: if DB check errors, keep the file rather than risking cross-user deletion.
    referenced.unwrap_or(true)
}

async fn delete_property_row_and_files(
    pool: &PgPool,
    upload_dir: &Path,
    existing: PropertyRow,
) -> AppResult<()> {
    sqlx::query("DELETE FROM properties WHERE id = $1")
        .bind(existing.id)
        .execute(pool)
        .await?;
    remove_unused_images(pool, upload_dir, existing.outside_images, existing.inside_images).await;
    Ok(())
}

/// Deletes the files of a listing that is gone, except those that something else still shows
pub async fn remove_unused_images(
    pool: &PgPool,
    upload_dir: &Path,
    outside: serde_json::Value,
    inside: serde_json::Value,
) {
    let outside: Vec<ImageItem> = serde_json::from_value(outside).unwrap_or_default();
    let inside: Vec<ImageItem> = serde_json::from_value(inside).unwrap_or_default();
    for img in outside.into_iter().chain(inside) {
        if !is_upload_still_referenced(pool, &img.original).await {
            remove_local_upload_if_owned(upload_dir, &img.original).await;
        }
        if img.thumbnail != img.original && !is_upload_still_referenced(pool, &img.thumbnail).await
        {
            remove_local_upload_if_owned(upload_dir, &img.thumbnail).await;
        }
    }
}
