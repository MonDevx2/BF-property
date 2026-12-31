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
    let upload_dir = std::env::temp_dir().join(format!("bf-v23-test-{}", Uuid::new_v4()));
    tokio::fs::create_dir_all(&upload_dir).await.unwrap();

    let mut cfg = Config::for_test(db_url.clone(), upload_dir);
    cfg.auth_rate_limit_per_minute = 300;
    cfg.write_rate_limit_per_minute = 300;
    cfg.rate_limit_per_minute = 500;

    let pool = create_pool(&db_url).await.expect("connect test db");
    run_migrations(&pool).await.expect("run migrations");
    sqlx::query(
        "TRUNCATE TABLE push_subscriptions, chat_reports, user_blocks, chat_messages, chat_rooms, security_audit_logs, property_reports, inquiry_replies, notifications, saved_searches, email_verification_tokens, contact_inquiries, favorites, properties, password_reset_tokens, refresh_tokens, subscriptions, users RESTART IDENTITY CASCADE",
    )
    .execute(&pool)
    .await
    .expect("truncate tables");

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
    let resp = app.clone().oneshot(builder.body(payload).unwrap()).await.unwrap();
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
async fn v2_3_rich_chat_blocks_reports_push_and_growth_features() {
    let (app, pool) = setup_app().await;

    let (seller_tok, seller_id) = register(&app, "seller23@test.local", "Seller Agent").await;
    let (buyer_tok, buyer_id) = register(&app, "buyer23@test.local", "Buyer Test").await;
    let (admin_tok, _) = register(&app, "admin23@test.local", "Admin User").await;
    sqlx::query("UPDATE users SET role = 'admin' WHERE email = 'admin23@test.local'")
        .execute(&pool)
        .await
        .unwrap();

    // Update seller agent profile
    let (st, prof) = req_json(
        &app,
        "PUT",
        "/api/v1/users/me",
        Some(&seller_tok),
        Some(json!({
            "display_name": "Seller Agent",
            "bio": "Top Sukhumvit condo specialist",
            "agency_name": "BF Premier Realty",
            "license_no": "TH-9988"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "profile update: {prof}");
    assert_eq!(prof["data"]["agency_name"], "BF Premier Realty");

    // Admin verifies agent
    let (st, va) = req_json(
        &app,
        "PATCH",
        &format!("/api/v1/admin/users/{seller_id}/verify-agent"),
        Some(&admin_tok),
        Some(json!({ "is_verified_agent": true })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "verify agent: {va}");
    assert_eq!(va["data"]["is_verified_agent"], true);

    // Reject javascript: virtual_tour_url
    let (st, _) = req_json(
        &app,
        "POST",
        "/api/v1/properties",
        Some(&seller_tok),
        Some(json!({
            "name": "Bad Tour Villa",
            "property_type": 1,
            "price": 5000000,
            "property_size": 100,
            "bedrooms": 3,
            "bathrooms": 2,
            "province": "กรุงเทพมหานคร",
            "virtual_tour_url": "javascript:alert(1)"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // Create 3 listings to test boost cap (max 2 for non-admin) and market benchmark
    let mut prop_ids = Vec::new();
    let mut slugs = Vec::new();
    for (idx, price) in [4_000_000i64, 5_000_000, 6_000_000].iter().enumerate() {
        let (st, res) = req_json(
            &app,
            "POST",
            "/api/v1/properties",
            Some(&seller_tok),
            Some(json!({
                "name": format!("Sukhumvit Home {idx}"),
                "property_type": 1,
                "listing_intent": "sale",
                "price": price,
                "property_size": 100.0,
                "bedrooms": 3,
                "bathrooms": 2,
                "district": "วัฒนา",
                "province": "กรุงเทพมหานคร",
                "virtual_tour_url": "https://my.matterport.com/show/?m=demo123"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "create prop {idx}: {res}");
        prop_ids.push(res["data"]["id"].as_str().unwrap().to_string());
        slugs.push(res["data"]["slug"].as_str().unwrap().to_string());
    }

    // Boost cap: 1st and 2nd succeed, 3rd returns 400
    let (st1, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{}/boost", prop_ids[0]),
        Some(&seller_tok),
        Some(json!({ "is_featured": true, "days": 7 })),
    )
    .await;
    assert_eq!(st1, StatusCode::OK);
    let (st2, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{}/boost", prop_ids[1]),
        Some(&seller_tok),
        Some(json!({ "is_featured": true })),
    )
    .await;
    assert_eq!(st2, StatusCode::OK);
    let (st3, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{}/boost", prop_ids[2]),
        Some(&seller_tok),
        Some(json!({ "is_featured": true })),
    )
    .await;
    assert_eq!(st3, StatusCode::BAD_REQUEST);

    // Public Agent Directory & Detail (privacy check: no email or password_hash)
    let (st, agents) = req_json(&app, "GET", "/api/v1/agents", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(agents["data"].as_array().unwrap().len(), 1);
    assert!(agents["data"][0].get("email").is_none());
    let (st, agent_detail) =
        req_json(&app, "GET", &format!("/api/v1/agents/{seller_id}"), None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(agent_detail["data"]["stats"]["featured_listings"], 2);

    // Market Price Benchmark (4M vs avg 5M => -20% below_market)
    let (st, bench) = req_json(
        &app,
        "GET",
        &format!("/api/v1/properties/{}/market-stats", slugs[0]),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "bench: {bench}");
    assert_eq!(bench["data"]["price_position"], "below_market");
    assert_eq!(bench["data"]["comparable_count"], 3);

    // Price Estimate helper
    let (st, est) = req_json(
        &app,
        "GET",
        "/api/v1/reference/price-estimate?province=%E0%B8%81%E0%B8%A3%E0%B8%B8%E0%B8%87%E0%B9%80%E0%B8%97%E0%B8%9E%E0%B8%A1%E0%B8%AB%E0%B8%B2%E0%B8%99%E0%B8%84%E0%B8%A3&property_type=1&listing_intent=sale&property_size=120",
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "est: {est}");
    assert_eq!(est["data"]["estimated_mid_price"], 6_000_000);

    // Rich Chat: open room, send location, image (valid /uploads/chat/...), viewing_card
    let (st, room_res) = req_json(
        &app,
        "POST",
        "/api/v1/chat/rooms",
        Some(&buyer_tok),
        Some(json!({ "property_id": prop_ids[0] })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let room_id = room_res["data"]["id"].as_str().unwrap().to_string();

    // Reject unsafe chat image URL
    let (st, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/chat/rooms/{room_id}/messages"),
        Some(&buyer_tok),
        Some(json!({
            "message_type": "image",
            "body": "floor plan",
            "metadata": { "image_url": "javascript:alert(1)" }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // Valid image + location + viewing card
    let (st, img_msg) = req_json(
        &app,
        "POST",
        &format!("/api/v1/chat/rooms/{room_id}/messages"),
        Some(&buyer_tok),
        Some(json!({
            "message_type": "image",
            "body": "Floor plan attached",
            "metadata": { "image_url": "/uploads/chat/demo-plan.png" }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "img msg: {img_msg}");

    let (st, loc_msg) = req_json(
        &app,
        "POST",
        &format!("/api/v1/chat/rooms/{room_id}/messages"),
        Some(&buyer_tok),
        Some(json!({
            "message_type": "location",
            "body": "Meet here",
            "metadata": { "latitude": 13.73, "longitude": 100.56, "label": "Sukhumvit 39" }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "loc msg: {loc_msg}");

    let (st, vc_msg) = req_json(
        &app,
        "POST",
        &format!("/api/v1/chat/rooms/{room_id}/messages"),
        Some(&buyer_tok),
        Some(json!({
            "message_type": "viewing_card",
            "body": "Request Saturday viewing",
            "metadata": { "viewing_date": "2027-01-16", "viewing_time": "14:00 - 15:00", "note": "With parking" }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "vc msg: {vc_msg}");
    let vc_id = vc_msg["data"]["id"].as_str().unwrap().to_string();

    // Buyer cannot self-confirm own viewing card
    let (st, _) = req_json(
        &app,
        "PATCH",
        &format!("/api/v1/chat/rooms/{room_id}/messages/{vc_id}/viewing"),
        Some(&buyer_tok),
        Some(json!({ "status": "confirmed" })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Seller confirms viewing card
    let (st, vc_upd) = req_json(
        &app,
        "PATCH",
        &format!("/api/v1/chat/rooms/{room_id}/messages/{vc_id}/viewing"),
        Some(&seller_tok),
        Some(json!({ "status": "confirmed" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "vc confirm: {vc_upd}");
    assert_eq!(vc_upd["data"]["metadata"]["status"], "confirmed");

    // In-chat search (?q=Saturday)
    let (st, searched) = req_json(
        &app,
        "GET",
        &format!("/api/v1/chat/rooms/{room_id}/messages?q=Saturday"),
        Some(&buyer_tok),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(searched["data"].as_array().unwrap().len(), 1);

    // Chat report + Admin moderation
    let (st, crep) = req_json(
        &app,
        "POST",
        &format!("/api/v1/chat/rooms/{room_id}/report"),
        Some(&buyer_tok),
        Some(json!({ "reason": "spam", "details": "Suspicious link" })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "chat report: {crep}");
    let crep_id = crep["data"]["id"].as_str().unwrap().to_string();
    let (st, creps) =
        req_json(&app, "GET", "/api/v1/admin/chat-reports", Some(&admin_tok), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(creps["data"].as_array().unwrap().len(), 1);
    let (st, _) = req_json(
        &app,
        "PATCH",
        &format!("/api/v1/admin/chat-reports/{crep_id}"),
        Some(&admin_tok),
        Some(json!({ "status": "resolved", "admin_note": "Checked" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Block user prevents messaging (403); unblock restores it
    let (st, _) = req_json(
        &app,
        "POST",
        "/api/v1/chat/blocks",
        Some(&seller_tok),
        Some(json!({ "user_id": buyer_id, "reason": "spam" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/chat/rooms/{room_id}/messages"),
        Some(&buyer_tok),
        Some(json!({ "body": "Blocked ping" })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, _) = req_json(
        &app,
        "DELETE",
        &format!("/api/v1/chat/blocks/{buyer_id}"),
        Some(&seller_tok),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/chat/rooms/{room_id}/messages"),
        Some(&buyer_tok),
        Some(json!({ "body": "Unblocked ping" })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    // Push device register -> list -> delete
    let (st, dev) = req_json(
        &app,
        "POST",
        "/api/v1/notifications/devices",
        Some(&buyer_tok),
        Some(json!({
            "platform": "web",
            "endpoint_or_token": "https://fcm.googleapis.com/fcm/send/buyer-12345",
            "p256dh": "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
            "auth_secret": "BTBZMqHH6r4Tts7J_aSIgg"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "push dev: {dev}");
    let dev_id = dev["data"]["id"].as_str().unwrap().to_string();
    let (st, devs) =
        req_json(&app, "GET", "/api/v1/notifications/devices", Some(&buyer_tok), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(devs["data"].as_array().unwrap().len(), 1);
    let (st, _) = req_json(
        &app,
        "DELETE",
        &format!("/api/v1/notifications/devices/{dev_id}"),
        Some(&buyer_tok),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
}
