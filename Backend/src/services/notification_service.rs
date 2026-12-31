use crate::config::Config;
use crate::dto::alert::CreateSavedSearchRequest;
use crate::error::{AppError, AppResult};
use crate::models::alert::{NotificationItem, NotificationsResponse, SavedSearch};
use crate::models::property::PropertyDto;
use crate::services::account_service::is_deleted_address;
use crate::services::notice::{Lang, Notice};
use crate::services::push_service;
use crate::utils::mailer::Mailer;
use crate::utils::web_push;
use sqlx::PgPool;
use std::collections::HashSet;
use uuid::Uuid;

/// Where a person reads mail, and in which language
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Reader {
    pub email: String,
    locale: String,
}

impl Reader {
    pub fn lang(&self) -> Lang {
        Lang::of(&self.locale)
    }
}

pub async fn lang_of(pool: &PgPool, user_id: Uuid) -> Lang {
    let locale: Result<String, _> = sqlx::query_scalar("SELECT locale FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await;
    Lang::of(locale.as_deref().unwrap_or("th"))
}

/// Writes a notification in the reader's own language. The push worker sends it on to their phone
/// and browser. Returns the reader, for callers that also send a mail.
pub async fn notify(pool: &PgPool, user_id: Uuid, notice: &Notice<'_>) -> AppResult<Reader> {
    let reader: Reader = sqlx::query_as("SELECT email, locale FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
    if is_deleted_address(&reader.email) {
        return Ok(reader);
    }
    let lang = reader.lang();
    sqlx::query(
        "INSERT INTO notifications (user_id, kind, title, body, link) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user_id)
    .bind(notice.kind())
    .bind(notice.title(lang))
    .bind(notice.body(lang))
    .bind(notice.link())
    .execute(pool)
    .await?;
    Ok(reader)
}

/// For places that go on when the notification could not be written
pub async fn notify_or_log(pool: &PgPool, user_id: Uuid, notice: &Notice<'_>) -> Option<Reader> {
    notify(pool, user_id, notice)
        .await
        .inspect_err(|e| tracing::error!(error = %e, kind = notice.kind(), "Could not notify"))
        .ok()
}

pub async fn set_locale(pool: &PgPool, user_id: Uuid, locale: &str) -> AppResult<()> {
    if !matches!(locale, "th" | "en" | "zh") {
        return Err(AppError::Validation("locale must be th, en or zh".to_string(), None));
    }
    sqlx::query("UPDATE users SET locale = $1 WHERE id = $2")
        .bind(locale)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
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
    struct Row {
        id: Uuid,
        user_id: Uuid,
        name: String,
        filters: serde_json::Value,
        notify_email: bool,
    }

    let mut told: HashSet<Uuid> = HashSet::new();
    let mut last = Uuid::nil();
    loop {
        let page: Result<Vec<Row>, _> = sqlx::query_as(
            r#"
            SELECT id, user_id, name, filters, notify_email
            FROM saved_searches
            WHERE id > $1 AND user_id <> $2
            ORDER BY id
            LIMIT 500
            "#,
        )
        .bind(last)
        .bind(prop.owner_id)
        .fetch_all(pool)
        .await;
        let page = match page {
            Ok(page) => page,
            Err(e) => {
                tracing::error!(error = %e, "Could not read the saved searches");
                return;
            }
        };
        let Some(newest) = page.last() else { return };
        last = newest.id;
        for s in &page {
            // Several searches of one person can match the same listing. They hear about it once.
            if told.contains(&s.user_id) || !filter_matches(&s.filters, prop) {
                continue;
            }
            told.insert(s.user_id);
            let notice = Notice::SavedSearch {
                search: &s.name,
                listing: &prop.name,
                province: &prop.province,
                price: prop.price,
                slug: &prop.slug,
            };
            if let Some(reader) = notify_or_log(pool, s.user_id, &notice).await {
                if s.notify_email {
                    mailer.send_notice(&reader.email, reader.lang(), &notice);
                }
            }
        }
    }
}

pub async fn notify_price_drop(pool: &PgPool, mailer: &Mailer, prop: &PropertyDto, old_price: i64) {
    let fans: Result<Vec<Uuid>, _> = sqlx::query_scalar(
        "SELECT user_id FROM favorites WHERE property_id = $1 AND user_id <> $2",
    )
    .bind(prop.id)
    .bind(prop.owner_id)
    .fetch_all(pool)
    .await;
    let notice = Notice::PriceDrop {
        listing: &prop.name,
        old_price,
        price: prop.price,
        slug: &prop.slug,
    };
    for user_id in fans.unwrap_or_default() {
        if let Some(reader) = notify_or_log(pool, user_id, &notice).await {
            mailer.send_notice(&reader.email, reader.lang(), &notice);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn register_push_device(
    pool: &PgPool,
    config: &Config,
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

    // An address that nothing can be sent to must fail here, while the person is still looking
    let reachable = if plat == "web" {
        push_service::is_push_service(endpoint, config.push_test_host.as_deref())
            && web_push::valid_keys(p256dh.unwrap_or_default(), auth_secret.unwrap_or_default())
    } else {
        config.fcm_service_account_file.is_some()
    };
    if !reachable {
        return Err(AppError::Validation(
            "This server cannot send alerts to this device".to_string(),
            None,
        ));
    }
    // One browser or phone belongs to whoever signed in on it last
    sqlx::query("DELETE FROM push_subscriptions WHERE endpoint_or_token = $1 AND user_id <> $2")
        .bind(endpoint)
        .bind(user_id)
        .execute(pool)
        .await?;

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
            asked_at: None,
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
