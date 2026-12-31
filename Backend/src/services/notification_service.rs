use crate::dto::alert::CreateSavedSearchRequest;
use crate::error::{AppError, AppResult};
use crate::models::alert::{NotificationItem, NotificationsResponse, SavedSearch};
use crate::models::property::PropertyDto;
use crate::utils::mailer::Mailer;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_notification(
    pool: &PgPool,
    user_id: Uuid,
    kind: &str,
    title: &str,
    body: &str,
    link: Option<&str>,
) -> AppResult<NotificationItem> {
    let item: NotificationItem = sqlx::query_as(
        r#"
        INSERT INTO notifications (user_id, kind, title, body, link)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, user_id, kind, title, body, link, is_read, created_at
        "#,
    )
    .bind(user_id)
    .bind(kind)
    .bind(title)
    .bind(body)
    .bind(link)
    .fetch_one(pool)
    .await?;
    Ok(item)
}

pub async fn list_notifications(pool: &PgPool, user_id: Uuid) -> AppResult<NotificationsResponse> {
    let items: Vec<NotificationItem> = sqlx::query_as(
        r#"
        SELECT id, user_id, kind, title, body, link, is_read, created_at
        FROM notifications
        WHERE user_id = $1
        ORDER BY created_at DESC
        LIMIT 50
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let unread_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notifications WHERE user_id = $1 AND is_read = FALSE",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(NotificationsResponse {
        items,
        unread_count,
    })
}

pub async fn mark_read(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<NotificationItem> {
    let item: NotificationItem = sqlx::query_as(
        r#"
        UPDATE notifications
        SET is_read = TRUE
        WHERE id = $1 AND user_id = $2
        RETURNING id, user_id, kind, title, body, link, is_read, created_at
        "#,
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Notification not found".to_string()))?;
    Ok(item)
}

pub async fn mark_all_read(pool: &PgPool, user_id: Uuid) -> AppResult<()> {
    sqlx::query("UPDATE notifications SET is_read = TRUE WHERE user_id = $1 AND is_read = FALSE")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_saved_searches(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<SavedSearch>> {
    let items: Vec<SavedSearch> = sqlx::query_as(
        r#"
        SELECT id, user_id, name, filters, notify_email, created_at
        FROM saved_searches
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(items)
}

pub async fn create_saved_search(
    pool: &PgPool,
    user_id: Uuid,
    req: CreateSavedSearchRequest,
) -> AppResult<SavedSearch> {
    if !req.filters.is_object() {
        return Err(AppError::Validation(
            "filters must be a JSON object".to_string(),
            None,
        ));
    }
    let serialized_len = serde_json::to_vec(&req.filters)
        .map(|v| v.len())
        .unwrap_or(usize::MAX);
    if serialized_len > 4096 {
        return Err(AppError::Validation(
            "filters payload must not exceed 4096 bytes".to_string(),
            None,
        ));
    }

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM saved_searches WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    if count >= 20 {
        return Err(AppError::BadRequest(
            "Maximum of 20 saved searches per account".to_string(),
        ));
    }

    let item: SavedSearch = sqlx::query_as(
        r#"
        INSERT INTO saved_searches (user_id, name, filters, notify_email)
        VALUES ($1, $2, $3, $4)
        RETURNING id, user_id, name, filters, notify_email, created_at
        "#,
    )
    .bind(user_id)
    .bind(req.name.trim())
    .bind(req.filters)
    .bind(req.notify_email.unwrap_or(true))
    .fetch_one(pool)
    .await?;
    Ok(item)
}

pub async fn delete_saved_search(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM saved_searches WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Saved search not found".to_string()));
    }
    Ok(())
}

fn filter_matches(filters: &serde_json::Value, p: &PropertyDto) -> bool {
    if let Some(intent) = filters
        .get("listing_intent")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !p.listing_intent.eq_ignore_ascii_case(intent) {
            return false;
        }
    }
    if let Some(prov) = filters
        .get("province")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if p.province != prov {
            return false;
        }
    }
    if let Some(pt) = filters.get("property_type").and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
    }) {
        if (1..=3).contains(&pt) && (p.property_type as i64) != pt {
            return false;
        }
    }
    if let Some(min_p) = filters.get("min_price").and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
    }) {
        if p.price < min_p {
            return false;
        }
    }
    if let Some(max_p) = filters.get("max_price").and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
    }) {
        if p.price > max_p {
            return false;
        }
    }
    if let Some(beds) = filters.get("bedrooms").and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
    }) {
        if beds > 0 && (p.bedrooms as i64) < beds {
            return false;
        }
    }
    if let Some(q) = filters
        .get("q")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
    {
        let haystack = format!(
            "{} {} {} {} {}",
            p.name, p.province, p.district, p.sub_district, p.detail
        )
        .to_ascii_lowercase();
        if !haystack.contains(&q) {
            return false;
        }
    }
    true
}

pub async fn notify_matching_saved_searches(pool: &PgPool, mailer: &Mailer, prop: &PropertyDto) {
    #[derive(sqlx::FromRow)]
    struct SavedSearchMatchRow {
        user_id: Uuid,
        name: String,
        filters: serde_json::Value,
        notify_email: bool,
        email: String,
    }

    let rows: Result<Vec<SavedSearchMatchRow>, _> = sqlx::query_as(
        r#"
        SELECT ss.user_id, ss.name, ss.filters, ss.notify_email, u.email
        FROM saved_searches ss
        JOIN users u ON u.id = ss.user_id
        WHERE ss.user_id != $1
        LIMIT 500
        "#,
    )
    .bind(prop.owner_id)
    .fetch_all(pool)
    .await;

    let Ok(searches) = rows else {
        return;
    };

    let link = format!("/properties/{}", prop.slug);
    for s in searches {
        if !filter_matches(&s.filters, prop) {
            continue;
        }
        let title = format!("New match for \"{}\"", s.name);
        let body = format!(
            "{} in {} ({} THB) matches your saved search.",
            prop.name, prop.province, prop.price
        );
        let _ = create_notification(
            pool,
            s.user_id,
            "saved_search_match",
            &title,
            &body,
            Some(&link),
        )
        .await;
        if s.notify_email {
            mailer
                .send_email(&s.email, &format!("BF-property: {title}"), &body)
                .await;
        }
    }
}

pub async fn notify_price_drop(pool: &PgPool, mailer: &Mailer, prop: &PropertyDto, old_price: i64) {
    let rows: Result<Vec<(Uuid, String)>, _> = sqlx::query_as(
        r#"
        SELECT f.user_id, u.email
        FROM favorites f
        JOIN users u ON u.id = f.user_id
        WHERE f.property_id = $1 AND f.user_id != $2
        "#,
    )
    .bind(prop.id)
    .bind(prop.owner_id)
    .fetch_all(pool)
    .await;

    let Ok(users) = rows else {
        return;
    };

    let link = format!("/properties/{}", prop.slug);
    let title = format!("Price dropped: {}", prop.name);
    let body = format!(
        "Good news! {} dropped from {} THB to {} THB.",
        prop.name, old_price, prop.price
    );

    for (uid, email) in users {
        let _ = create_notification(pool, uid, "price_drop", &title, &body, Some(&link)).await;
        mailer
            .send_email(&email, &format!("BF-property: {title}"), &body)
            .await;
    }
}

pub async fn register_push_device(
    pool: &PgPool,
    user_id: Uuid,
    platform: &str,
    endpoint_or_token: &str,
    p256dh: Option<&str>,
    auth_secret: Option<&str>,
    enabled: bool,
) -> AppResult<crate::models::chat::PushSubscriptionItem> {
    let plat = platform.trim().to_ascii_lowercase();
    if !matches!(plat.as_str(), "web" | "android" | "ios") {
        return Err(AppError::Validation(
            "platform must be web, android, or ios".to_string(),
            None,
        ));
    }
    let endpoint = endpoint_or_token.trim();
    if endpoint.len() < 5 || endpoint.len() > 1000 {
        return Err(AppError::Validation(
            "endpoint_or_token must be 5-1000 characters".to_string(),
            None,
        ));
    }

    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM push_subscriptions WHERE user_id = $1 AND endpoint_or_token != $2",
    )
    .bind(user_id)
    .bind(endpoint)
    .fetch_one(pool)
    .await?;
    if count >= 10 {
        return Err(AppError::BadRequest(
            "Maximum of 10 push devices per account".to_string(),
        ));
    }

    let item: crate::models::chat::PushSubscriptionItem = sqlx::query_as(
        r#"
        INSERT INTO push_subscriptions (user_id, platform, endpoint_or_token, p256dh, auth_secret, enabled)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (user_id, endpoint_or_token) DO UPDATE
            SET platform = EXCLUDED.platform,
                p256dh = EXCLUDED.p256dh,
                auth_secret = EXCLUDED.auth_secret,
                enabled = EXCLUDED.enabled
        RETURNING id, user_id, platform, endpoint_or_token, enabled, created_at, updated_at
        "#,
    )
    .bind(user_id)
    .bind(&plat)
    .bind(endpoint)
    .bind(p256dh.map(str::trim).filter(|s| !s.is_empty()))
    .bind(auth_secret.map(str::trim).filter(|s| !s.is_empty()))
    .bind(enabled)
    .fetch_one(pool)
    .await?;
    Ok(item)
}

pub async fn list_push_devices(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Vec<crate::models::chat::PushSubscriptionItem>> {
    let items: Vec<crate::models::chat::PushSubscriptionItem> = sqlx::query_as(
        r#"
        SELECT id, user_id, platform, endpoint_or_token, enabled, created_at, updated_at
        FROM push_subscriptions
        WHERE user_id = $1
        ORDER BY updated_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(items)
}

pub async fn delete_push_device(pool: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM push_subscriptions WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Push subscription not found".to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn sample_dto() -> PropertyDto {
        PropertyDto {
            id: Uuid::new_v4(),
            owner_id: Uuid::new_v4(),
            slug: "sample".into(),
            name: "Modern Loft Bangkok".into(),
            project_name: None,
            building: None,
            property_type: 3,
            listing_intent: "rent".into(),
            status: 1,
            price: 25_000,
            rent_deposit: Some(50_000),
            min_lease_months: Some(12),
            is_verified: true,
            is_featured: false,
            featured_until: None,
            virtual_tour_url: None,
            video_tour_url: None,
            last_price: None,
            property_size: 48.0,
            price_per_unit: 520.83,
            family_size: 1,
            bedrooms: 2,
            bathrooms: 1,
            floors: 12,
            parking_spaces: 1,
            year_built: Some(2023),
            detail: "Near BTS".into(),
            latitude: 13.73,
            longitude: 100.56,
            address: "".into(),
            landmark: "".into(),
            sub_district: "".into(),
            district: "วัฒนา".into(),
            province: "กรุงเทพมหานคร".into(),
            zip_code: "10110".into(),
            furniture: vec![],
            central_services: vec![],
            nearby_places: vec![],
            first_image: None,
            outside_images: vec![],
            inside_images: vec![],
            contact_email: "a@b.com".into(),
            owner_name: "Owner".into(),
            view_count: 0,
            share_count: 0,
            review_status: "approved".into(),
            review_note: None,
            is_favorite: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn matches_saved_search_filters() {
        let p = sample_dto();
        let ok = serde_json::json!({
            "listing_intent": "rent",
            "province": "กรุงเทพมหานคร",
            "max_price": "30000",
            "bedrooms": 2,
            "property_type": 3
        });
        assert!(filter_matches(&ok, &p));

        let wrong_intent = serde_json::json!({ "listing_intent": "sale" });
        assert!(!filter_matches(&wrong_intent, &p));

        let too_expensive = serde_json::json!({ "max_price": 20000 });
        assert!(!filter_matches(&too_expensive, &p));
    }
}
