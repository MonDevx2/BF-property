use axum::body::Body;
use axum::http::{Request, StatusCode};
use bf_property_api::config::Config;
use bf_property_api::db::{create_pool, run_migrations};
use bf_property_api::services::chat_hub::ChatHub;
use bf_property_api::services::exchange_rate_service::ExchangeRateService;
use bf_property_api::utils::mailer::Mailer;
use bf_property_api::{build_router, AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use serial_test::serial;
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> (axum::Router, sqlx::PgPool) {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://bfproperty:bfproperty@localhost:5432/bfproperty_test".to_string()
    });
    let upload_dir = std::env::temp_dir().join(format!("bf-v24-test-{}", Uuid::new_v4()));
    tokio::fs::create_dir_all(&upload_dir).await.unwrap();

    let mut cfg = Config::for_test(db_url.clone(), upload_dir);
    cfg.auth_rate_limit_per_minute = 300;
    cfg.write_rate_limit_per_minute = 300;
    cfg.rate_limit_per_minute = 500;

    let pool = create_pool(&db_url).await.expect("connect test db");
    run_migrations(&pool).await.expect("run migrations");
    sqlx::query(
        "TRUNCATE TABLE property_shares, push_subscriptions, chat_reports, user_blocks, chat_messages, chat_rooms, security_audit_logs, property_reports, inquiry_replies, notifications, saved_searches, email_verification_tokens, contact_inquiries, favorites, properties, password_reset_tokens, refresh_tokens, subscriptions, users RESTART IDENTITY CASCADE",
    )
    .execute(&pool)
    .await
    .expect("truncate tables");
    sqlx::query("DELETE FROM bank_interest_rates WHERE code = 'TESTBANK'")
        .execute(&pool)
        .await
        .expect("cleanup test bank");

    let state = AppState {
        pool: pool.clone(),
        mailer: Mailer::from_config(&cfg),
        exchange_rates: ExchangeRateService::new(),
        chat_hub: ChatHub::new(),
        config: cfg,
    };
    (build_router(state), pool)
}

async fn req_json(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header("Authorization", format!("Bearer {t}"));
    }
    let payload = if let Some(v) = body {
        builder = builder.header("Content-Type", "application/json");
        Body::from(v.to_string())
    } else {
        Body::empty()
    };
    let resp = app
        .clone()
        .oneshot(builder.body(payload).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let parsed = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, parsed)
}

async fn register(app: &axum::Router, email: &str, name: &str) -> (String, String) {
    let (st, res) = req_json(
        app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "password": "Password123!",
            "display_name": name
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "register failed: {res}");
    (
        res["data"]["access_token"].as_str().unwrap().to_string(),
        res["data"]["user"]["id"].as_str().unwrap().to_string(),
    )
}

#[tokio::test]
#[serial]
async fn v2_4_social_share_and_bank_rates_crud() {
    let (app, pool) = setup_app().await;
    let (seller_token, _seller_id) = register(&app, "seller24@example.com", "Seller 24").await;
    let (admin_token, admin_id) = register(&app, "admin24@example.com", "Admin 24").await;
    sqlx::query("UPDATE users SET role = 'admin' WHERE id = $1")
        .bind(Uuid::parse_str(&admin_id).unwrap())
        .execute(&pool)
        .await
        .unwrap();

    // Create a property
    let (st, created) = req_json(
        &app,
        "POST",
        "/api/v1/properties",
        Some(&seller_token),
        Some(json!({
            "name": "Bangkok Share Villa",
            "property_type": 1,
            "listing_intent": "sale",
            "status": 1,
            "price": 6500000,
            "property_size": 75.0,
            "family_size": 2,
            "bedrooms": 3,
            "bathrooms": 3,
            "floors": 2,
            "parking_spaces": 2,
            "detail": "Shareable modern home",
            "latitude": 13.73,
            "longitude": 100.56,
            "address": "99 Sukhumvit",
            "landmark": "BTS",
            "sub_district": "คลองเตยเหนือ",
            "district": "วัฒนา",
            "province": "กรุงเทพมหานคร",
            "zip_code": "10110"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create property: {created}");
    let prop_id = created["data"]["id"].as_str().unwrap().to_string();
    assert_eq!(created["data"]["share_count"].as_i64(), Some(0));

    // Record valid shares (anonymous + authenticated)
    let (st, sh1) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{prop_id}/share"),
        None,
        Some(json!({ "channel": "facebook" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "share facebook: {sh1}");
    assert_eq!(sh1["data"]["share_count"].as_i64(), Some(1));

    let (st, sh2) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{prop_id}/share"),
        Some(&seller_token),
        Some(json!({ "channel": "line" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "share line: {sh2}");
    assert_eq!(sh2["data"]["share_count"].as_i64(), Some(2));

    // Invalid channel rejected
    let (st, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{prop_id}/share"),
        None,
        Some(json!({ "channel": "evil_channel" })),
    )
    .await;
    assert!(
        st == StatusCode::BAD_REQUEST || st == StatusCode::UNPROCESSABLE_ENTITY,
        "expected 400/422 for invalid channel, got {st}"
    );

    // Owner analytics reports total_shares == 2
    let (st, analytics) =
        req_json(&app, "GET", "/api/v1/properties/mine/analytics", Some(&seller_token), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(analytics["data"]["total_shares"].as_i64(), Some(2));

    // Missing property returns 404
    let (st, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{}/share", Uuid::new_v4()),
        None,
        Some(json!({ "channel": "x" })),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // Public bank rates returns >= 8 seeded active Thai banks ordered by sort_order
    let (st, pub_banks) = req_json(&app, "GET", "/api/v1/reference/bank-rates", None, None).await;
    assert_eq!(st, StatusCode::OK, "bank rates: {pub_banks}");
    let list = pub_banks["data"].as_array().unwrap();
    assert!(list.len() >= 8, "expected >= 8 seeded banks, got {}", list.len());
    assert_eq!(list[0]["code"].as_str(), Some("GHB"));

    // Non-admin blocked from admin bank-rates endpoints
    let (st, _) = req_json(&app, "GET", "/api/v1/admin/bank-rates", Some(&seller_token), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = req_json(
        &app,
        "POST",
        "/api/v1/admin/bank-rates",
        Some(&seller_token),
        Some(json!({
            "code": "TESTBANK",
            "name_th": "ธนาคารทดสอบ",
            "name_en": "Test Bank",
            "brand_color": "#112233",
            "mrr_rate": 6.5,
            "promo_rate_3y": 2.8,
            "effective_rate": 4.5,
            "max_ltv_percent": 95,
            "max_term_years": 35
        })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Admin validation rejects dangerous brand_color and out-of-range rate
    let (st, _) = req_json(
        &app,
        "POST",
        "/api/v1/admin/bank-rates",
        Some(&admin_token),
        Some(json!({
            "code": "BADHEX",
            "name_th": "ทดสอบ",
            "name_en": "Bad Hex",
            "brand_color": "javascript:x",
            "mrr_rate": 6.5,
            "promo_rate_3y": 2.8,
            "effective_rate": 4.5,
            "max_ltv_percent": 90,
            "max_term_years": 30
        })),
    )
    .await;
    assert!(st == StatusCode::BAD_REQUEST || st == StatusCode::UNPROCESSABLE_ENTITY);

    let (st, _) = req_json(
        &app,
        "POST",
        "/api/v1/admin/bank-rates",
        Some(&admin_token),
        Some(json!({
            "code": "BADRATE",
            "name_th": "ทดสอบ",
            "name_en": "Bad Rate",
            "brand_color": "#112233",
            "mrr_rate": 99.0,
            "promo_rate_3y": 2.8,
            "effective_rate": 4.5,
            "max_ltv_percent": 90,
            "max_term_years": 30
        })),
    )
    .await;
    assert!(st == StatusCode::BAD_REQUEST || st == StatusCode::UNPROCESSABLE_ENTITY);

    // Admin creates TESTBANK
    let (st, created_bank) = req_json(
        &app,
        "POST",
        "/api/v1/admin/bank-rates",
        Some(&admin_token),
        Some(json!({
            "code": "testbank",
            "name_th": "ธนาคารทดสอบ",
            "name_en": "Test Bank",
            "brand_color": "#0088cc",
            "mrr_rate": 6.75,
            "promo_rate_3y": 2.75,
            "effective_rate": 4.55,
            "max_ltv_percent": 95,
            "max_term_years": 35,
            "note_th": "โปรทดสอบ",
            "note_en": "Test promo",
            "is_active": true,
            "sort_order": 99
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create bank: {created_bank}");
    let bank_id = created_bank["data"]["id"].as_str().unwrap().to_string();
    assert_eq!(created_bank["data"]["code"].as_str(), Some("TESTBANK"));

    // Visible in public list
    let (_, pub_after_create) =
        req_json(&app, "GET", "/api/v1/reference/bank-rates", None, None).await;
    assert!(pub_after_create["data"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["code"] == "TESTBANK"));

    // Admin updates TESTBANK to inactive with new rate
    let (st, updated_bank) = req_json(
        &app,
        "PUT",
        &format!("/api/v1/admin/bank-rates/{bank_id}"),
        Some(&admin_token),
        Some(json!({
            "code": "TESTBANK",
            "name_th": "ธนาคารทดสอบ อัปเดต",
            "name_en": "Test Bank Updated",
            "brand_color": "#112233",
            "mrr_rate": 6.50,
            "promo_rate_3y": 2.50,
            "effective_rate": 4.25,
            "max_ltv_percent": 100,
            "max_term_years": 40,
            "is_active": false,
            "sort_order": 99
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "update bank: {updated_bank}");
    assert_eq!(updated_bank["data"]["is_active"].as_bool(), Some(false));

    // Hidden from public, still visible in admin
    let (_, pub_after_hide) =
        req_json(&app, "GET", "/api/v1/reference/bank-rates", None, None).await;
    assert!(!pub_after_hide["data"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["code"] == "TESTBANK"));

    let (_, admin_list) =
        req_json(&app, "GET", "/api/v1/admin/bank-rates", Some(&admin_token), None).await;
    assert!(admin_list["data"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["code"] == "TESTBANK"));

    // Delete TESTBANK
    let (st, _) = req_json(
        &app,
        "DELETE",
        &format!("/api/v1/admin/bank-rates/{bank_id}"),
        Some(&admin_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
}
