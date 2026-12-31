use crate::error::{AppError, AppResult};
use crate::models::market::{
    AgentProfileResponse, AgentProfileStats, AgentSummary, MarketStatsResponse,
    PriceEstimateResponse,
};
use crate::models::property::{PropertyDto, PropertyRow};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
struct RawAgentRow {
    id: Uuid,
    display_name: String,
    photo_url: Option<String>,
    bio: String,
    agency_name: Option<String>,
    license_no: Option<String>,
    is_verified_agent: bool,
    response_rate: i16,
    listing_count: i64,
    verified_listings: i64,
    total_views: i64,
    avg_rating: f64,
    review_count: i64,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<RawAgentRow> for AgentSummary {
    fn from(r: RawAgentRow) -> Self {
        Self {
            id: r.id,
            display_name: r.display_name,
            photo_url: r.photo_url,
            bio: r.bio,
            agency_name: r.agency_name,
            license_no: r.license_no,
            is_verified_agent: r.is_verified_agent,
            response_rate: r.response_rate,
            listing_count: r.listing_count,
            verified_listings: r.verified_listings,
            total_views: r.total_views,
            avg_rating: (r.avg_rating * 100.0).round() / 100.0,
            review_count: r.review_count,
            member_since: r.created_at,
        }
    }
}

pub async fn list_agents(pool: &PgPool) -> AppResult<Vec<AgentSummary>> {
    let rows: Vec<RawAgentRow> = sqlx::query_as(
        r#"
        SELECT u.id, u.display_name, u.photo_url, u.bio, u.agency_name, u.license_no,
               u.is_verified_agent, u.response_rate, u.created_at,
               COUNT(p.id)::bigint AS listing_count,
               COALESCE(SUM(CASE WHEN p.is_verified THEN 1 ELSE 0 END), 0)::bigint AS verified_listings,
               COALESCE(SUM(p.view_count), 0)::bigint AS total_views,
               COALESCE((SELECT AVG(r.rating::double precision) FROM agent_reviews r WHERE r.agent_id = u.id), 0.0) AS avg_rating,
               COALESCE((SELECT COUNT(*) FROM agent_reviews r WHERE r.agent_id = u.id), 0)::bigint AS review_count
        FROM users u
        JOIN properties p ON p.owner_id = u.id AND p.is_public
        GROUP BY u.id
        ORDER BY u.is_verified_agent DESC, COUNT(p.id) DESC, COALESCE(SUM(p.view_count), 0) DESC
        LIMIT 50
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(AgentSummary::from).collect())
}

pub async fn get_agent_profile(
    pool: &PgPool,
    agent_id: Uuid,
    viewer_id: Option<Uuid>,
) -> AppResult<AgentProfileResponse> {
    let row: Option<RawAgentRow> = sqlx::query_as(
        r#"
        SELECT u.id, u.display_name, u.photo_url, u.bio, u.agency_name, u.license_no,
               u.is_verified_agent, u.response_rate, u.created_at,
               COUNT(p.id)::bigint AS listing_count,
               COALESCE(SUM(CASE WHEN p.is_verified THEN 1 ELSE 0 END), 0)::bigint AS verified_listings,
               COALESCE(SUM(p.view_count), 0)::bigint AS total_views,
               COALESCE((SELECT AVG(r.rating::double precision) FROM agent_reviews r WHERE r.agent_id = u.id), 0.0) AS avg_rating,
               COALESCE((SELECT COUNT(*) FROM agent_reviews r WHERE r.agent_id = u.id), 0)::bigint AS review_count
        FROM users u
        LEFT JOIN properties p ON p.owner_id = u.id AND p.is_public
        WHERE u.id = $1
        GROUP BY u.id
        "#,
    )
    .bind(agent_id)
    .fetch_optional(pool)
    .await?;

    let raw_agent = row.ok_or_else(|| AppError::NotFound("Agent not found".to_string()))?;
    let prop_rows: Vec<PropertyRow> = sqlx::query_as(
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
               CASE WHEN f.user_id IS NOT NULL THEN TRUE ELSE FALSE END AS is_favorite,
               p.created_at, p.updated_at
        FROM properties p
        JOIN users u ON u.id = p.owner_id
        LEFT JOIN favorites f ON f.property_id = p.id AND f.user_id = $1
        WHERE p.owner_id = $2 AND p.is_public
        ORDER BY CASE WHEN p.is_featured AND (p.featured_until IS NULL OR p.featured_until > NOW()) THEN 1 ELSE 0 END DESC,
                 p.created_at DESC
        LIMIT 50
        "#,
    )
    .bind(viewer_id)
    .bind(agent_id)
    .fetch_all(pool)
    .await?;

    let properties: Vec<PropertyDto> = prop_rows.into_iter().map(PropertyDto::from).collect();
    let total_listings = properties.len() as i64;
    let verified_listings = properties.iter().filter(|p| p.is_verified).count() as i64;
    let featured_listings = properties.iter().filter(|p| p.is_featured).count() as i64;
    let total_views = properties.iter().map(|p| p.view_count).sum();
    let avg_price = if properties.is_empty() {
        0
    } else {
        properties.iter().map(|p| p.price).sum::<i64>() / total_listings
    };

    Ok(AgentProfileResponse {
        agent: AgentSummary::from(raw_agent),
        stats: AgentProfileStats {
            total_listings,
            verified_listings,
            featured_listings,
            total_views,
            avg_price,
        },
        properties,
    })
}

fn fallback_unit_price(property_type: i16, intent: &str) -> f64 {
    if intent == "rent" {
        match property_type {
            3 => 550.0,
            2 => 260.0,
            _ => 220.0,
        }
    } else {
        match property_type {
            3 => 95_000.0,
            2 => 36_000.0,
            _ => 42_000.0,
        }
    }
}

pub async fn get_market_stats(pool: &PgPool, id_or_slug: &str) -> AppResult<MarketStatsResponse> {
    #[derive(FromRow)]
    struct TargetRow {
        id: Uuid,
        property_type: i16,
        listing_intent: String,
        price: i64,
        property_size: f64,
        district: String,
        province: String,
    }

    let target: Option<TargetRow> = if let Ok(uuid) = Uuid::parse_str(id_or_slug) {
        sqlx::query_as(
            "SELECT id, property_type, listing_intent, price, property_size, district, province FROM properties WHERE id = $1 AND is_public",
        )
        .bind(uuid)
        .fetch_optional(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, property_type, listing_intent, price, property_size, district, province FROM properties WHERE slug = $1 AND is_public",
        )
        .bind(id_or_slug)
        .fetch_optional(pool)
        .await?
    };

    let t = target.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    let prop_ppu = if t.property_size > 0.0 {
        (t.price as f64) / t.property_size
    } else {
        0.0
    };

    let (dist_avg, dist_cnt): (Option<f64>, i64) = sqlx::query_as(
        r#"
        SELECT AVG(price::double precision / NULLIF(property_size, 0)), COUNT(*)
        FROM properties
        WHERE is_public AND property_type = $1 AND listing_intent = $2
          AND province = $3 AND district = $4 AND district != ''
        "#,
    )
    .bind(t.property_type)
    .bind(&t.listing_intent)
    .bind(&t.province)
    .bind(&t.district)
    .fetch_one(pool)
    .await?;

    let (prov_avg, prov_cnt): (Option<f64>, i64) = sqlx::query_as(
        r#"
        SELECT AVG(price::double precision / NULLIF(property_size, 0)), COUNT(*)
        FROM properties
        WHERE is_public AND property_type = $1 AND listing_intent = $2 AND province = $3
        "#,
    )
    .bind(t.property_type)
    .bind(&t.listing_intent)
    .bind(&t.province)
    .fetch_one(pool)
    .await?;

    let (global_avg, global_cnt): (Option<f64>, i64) = sqlx::query_as(
        r#"
        SELECT AVG(price::double precision / NULLIF(property_size, 0)), COUNT(*)
        FROM properties
        WHERE is_public AND property_type = $1 AND listing_intent = $2
        "#,
    )
    .bind(t.property_type)
    .bind(&t.listing_intent)
    .fetch_one(pool)
    .await?;

    let fb = fallback_unit_price(t.property_type, &t.listing_intent);
    let province_avg = prov_avg.or(global_avg).unwrap_or(fb);
    let (area_avg, comparable_count, used_fallback) = if dist_cnt >= 2 {
        (dist_avg.unwrap_or(province_avg), dist_cnt, false)
    } else if prov_cnt >= 1 {
        (prov_avg.unwrap_or(province_avg), prov_cnt, false)
    } else if global_cnt >= 1 {
        (global_avg.unwrap_or(fb), global_cnt, false)
    } else {
        (fb, 0, true)
    };
    let district_avg = dist_avg.unwrap_or(area_avg);

    let diff_percent = if area_avg > 0.0 {
        (((prop_ppu - area_avg) / area_avg) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let price_position = if diff_percent <= -5.0 {
        "below_market"
    } else if diff_percent >= 5.0 {
        "above_market"
    } else {
        "fair_market"
    };

    let mid = (area_avg * t.property_size).round() as i64;
    let min_p = ((mid as f64) * 0.9).round() as i64;
    let max_p = ((mid as f64) * 1.1).round() as i64;

    Ok(MarketStatsResponse {
        property_id: t.id,
        listing_intent: t.listing_intent,
        property_type: t.property_type,
        province: t.province,
        district: t.district,
        property_price_per_unit: (prop_ppu * 100.0).round() / 100.0,
        district_avg_per_unit: (district_avg * 100.0).round() / 100.0,
        province_avg_per_unit: (province_avg * 100.0).round() / 100.0,
        area_avg_per_unit: (area_avg * 100.0).round() / 100.0,
        comparable_count,
        diff_percent_vs_area: diff_percent,
        price_position: price_position.to_string(),
        estimated_min_price: min_p,
        estimated_mid_price: mid,
        estimated_max_price: max_p,
        used_fallback,
    })
}

pub async fn estimate_price(
    pool: &PgPool,
    province: &str,
    district: &str,
    property_type: i16,
    intent: &str,
    property_size: f64,
) -> AppResult<PriceEstimateResponse> {
    let pt = property_type.clamp(1, 3);
    let li = if intent.trim().eq_ignore_ascii_case("rent") {
        "rent"
    } else {
        "sale"
    };
    let size = property_size.clamp(1.0, 100_000.0);
    let prov = province.trim();
    let dist = district.trim();

    let (dist_avg, dist_cnt): (Option<f64>, i64) = if !dist.is_empty() {
        sqlx::query_as(
            r#"
            SELECT AVG(price::double precision / NULLIF(property_size, 0)), COUNT(*)
            FROM properties
            WHERE is_public AND property_type = $1 AND listing_intent = $2
              AND province = $3 AND district = $4
            "#,
        )
        .bind(pt)
        .bind(li)
        .bind(prov)
        .bind(dist)
        .fetch_one(pool)
        .await?
    } else {
        (None, 0)
    };

    let (prov_avg, prov_cnt): (Option<f64>, i64) = if !prov.is_empty() {
        sqlx::query_as(
            r#"
            SELECT AVG(price::double precision / NULLIF(property_size, 0)), COUNT(*)
            FROM properties
            WHERE is_public AND property_type = $1 AND listing_intent = $2 AND province = $3
            "#,
        )
        .bind(pt)
        .bind(li)
        .bind(prov)
        .fetch_one(pool)
        .await?
    } else {
        (None, 0)
    };

    let (avg_ppu, cnt, used_fallback) = if dist_cnt >= 1 {
        (dist_avg.unwrap_or_else(|| fallback_unit_price(pt, li)), dist_cnt, false)
    } else if prov_cnt >= 1 {
        (prov_avg.unwrap_or_else(|| fallback_unit_price(pt, li)), prov_cnt, false)
    } else {
        (fallback_unit_price(pt, li), 0, true)
    };

    let mid = (avg_ppu * size).round() as i64;
    Ok(PriceEstimateResponse {
        province: prov.to_string(),
        district: dist.to_string(),
        property_type: pt,
        listing_intent: li.to_string(),
        property_size: size,
        avg_price_per_unit: (avg_ppu * 100.0).round() / 100.0,
        comparable_count: cnt,
        estimated_min_price: ((mid as f64) * 0.9).round() as i64,
        estimated_mid_price: mid,
        estimated_max_price: ((mid as f64) * 1.1).round() as i64,
        used_fallback,
    })
}

struct NormalizedBankRate {
    code: String,
    name_th: String,
    name_en: String,
    brand_color: String,
    note_th: String,
    note_en: String,
    is_active: bool,
    sort_order: i32,
}

fn validate_and_normalize_bank_rate(
    req: &crate::dto::admin::UpsertBankRateRequest,
) -> AppResult<NormalizedBankRate> {
    let code = req.code.trim().to_ascii_uppercase();
    if code.len() < 2
        || code.len() > 24
        || !code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(AppError::Validation(
            "Bank code must be 2-24 ASCII alphanumeric characters, '_' or '-'".to_string(),
            None,
        ));
    }

    let name_th = req.name_th.trim().to_string();
    let name_en = req.name_en.trim().to_string();
    if name_th.len() < 2 || name_en.len() < 2 {
        return Err(AppError::Validation(
            "Bank Thai and English names are required".to_string(),
            None,
        ));
    }

    let brand_color = req
        .brand_color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("#1E4598")
        .to_ascii_uppercase();
    let valid_hex = brand_color.len() == 7
        && brand_color.starts_with('#')
        && brand_color[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if !valid_hex {
        return Err(AppError::Validation(
            "brand_color must be a valid #RRGGBB hex color".to_string(),
            None,
        ));
    }

    if !req.mrr_rate.is_finite()
        || !req.promo_rate_3y.is_finite()
        || !req.effective_rate.is_finite()
    {
        return Err(AppError::Validation(
            "Interest rates must be finite numbers".to_string(),
            None,
        ));
    }

    let note_th = req.note_th.as_deref().unwrap_or("").trim().to_string();
    let note_en = req.note_en.as_deref().unwrap_or("").trim().to_string();
    let is_active = req.is_active.unwrap_or(true);
    let sort_order = req.sort_order.unwrap_or(50);

    Ok(NormalizedBankRate {
        code,
        name_th,
        name_en,
        brand_color,
        note_th,
        note_en,
        is_active,
        sort_order,
    })
}

fn map_bank_db_err(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.code().as_deref() == Some("23505") {
            return AppError::Conflict("Bank code already exists".to_string());
        }
    }
    AppError::from(err)
}

pub async fn list_bank_rates(
    pool: &PgPool,
    include_inactive: bool,
) -> AppResult<Vec<crate::models::market::BankInterestRate>> {
    let items: Vec<crate::models::market::BankInterestRate> = if include_inactive {
        sqlx::query_as(
            "SELECT * FROM bank_interest_rates ORDER BY sort_order ASC, code ASC",
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT * FROM bank_interest_rates WHERE is_active = TRUE ORDER BY sort_order ASC, code ASC",
        )
        .fetch_all(pool)
        .await?
    };
    Ok(items)
}

pub async fn create_bank_rate(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    req: crate::dto::admin::UpsertBankRateRequest,
) -> AppResult<crate::models::market::BankInterestRate> {
    let norm = validate_and_normalize_bank_rate(&req)?;

    let item: crate::models::market::BankInterestRate = sqlx::query_as(
        r#"
        INSERT INTO bank_interest_rates (
            code, name_th, name_en, brand_color,
            mrr_rate, promo_rate_3y, effective_rate,
            max_ltv_percent, max_term_years,
            note_th, note_en, is_active, sort_order
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)
        RETURNING *
        "#,
    )
    .bind(&norm.code)
    .bind(&norm.name_th)
    .bind(&norm.name_en)
    .bind(&norm.brand_color)
    .bind(req.mrr_rate)
    .bind(req.promo_rate_3y)
    .bind(req.effective_rate)
    .bind(req.max_ltv_percent)
    .bind(req.max_term_years)
    .bind(&norm.note_th)
    .bind(&norm.note_en)
    .bind(norm.is_active)
    .bind(norm.sort_order)
    .fetch_one(pool)
    .await
    .map_err(map_bank_db_err)?;

    let id_str = item.id.to_string();
    crate::services::audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin.bank_rate.create",
        Some("bank_interest_rate"),
        Some(&id_str),
        serde_json::json!({
            "code": item.code,
            "promo_rate_3y": item.promo_rate_3y,
            "effective_rate": item.effective_rate,
        }),
    )
    .await;

    Ok(item)
}

pub async fn update_bank_rate(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    id: Uuid,
    req: crate::dto::admin::UpsertBankRateRequest,
) -> AppResult<crate::models::market::BankInterestRate> {
    let norm = validate_and_normalize_bank_rate(&req)?;

    let item: Option<crate::models::market::BankInterestRate> = sqlx::query_as(
        r#"
        UPDATE bank_interest_rates
        SET code = $2,
            name_th = $3,
            name_en = $4,
            brand_color = $5,
            mrr_rate = $6,
            promo_rate_3y = $7,
            effective_rate = $8,
            max_ltv_percent = $9,
            max_term_years = $10,
            note_th = $11,
            note_en = $12,
            is_active = $13,
            sort_order = $14
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(&norm.code)
    .bind(&norm.name_th)
    .bind(&norm.name_en)
    .bind(&norm.brand_color)
    .bind(req.mrr_rate)
    .bind(req.promo_rate_3y)
    .bind(req.effective_rate)
    .bind(req.max_ltv_percent)
    .bind(req.max_term_years)
    .bind(&norm.note_th)
    .bind(&norm.note_en)
    .bind(norm.is_active)
    .bind(norm.sort_order)
    .fetch_optional(pool)
    .await
    .map_err(map_bank_db_err)?;

    let item = item.ok_or_else(|| AppError::NotFound("Bank interest rate not found".to_string()))?;
    let id_str = item.id.to_string();
    crate::services::audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin.bank_rate.update",
        Some("bank_interest_rate"),
        Some(&id_str),
        serde_json::json!({
            "code": item.code,
            "promo_rate_3y": item.promo_rate_3y,
            "effective_rate": item.effective_rate,
            "is_active": item.is_active,
        }),
    )
    .await;

    Ok(item)
}

pub async fn delete_bank_rate(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    id: Uuid,
) -> AppResult<()> {
    let deleted: Option<(String,)> =
        sqlx::query_as("DELETE FROM bank_interest_rates WHERE id = $1 RETURNING code")
            .bind(id)
            .fetch_optional(pool)
            .await?;

    let (code,) =
        deleted.ok_or_else(|| AppError::NotFound("Bank interest rate not found".to_string()))?;
    let id_str = id.to_string();
    crate::services::audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin.bank_rate.delete",
        Some("bank_interest_rate"),
        Some(&id_str),
        serde_json::json!({ "code": code }),
    )
    .await;

    Ok(())
}
