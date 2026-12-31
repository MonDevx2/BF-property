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
    let upload_dir = std::env::temp_dir().join(format!("bf-v25-test-{}", Uuid::new_v4()));
    tokio::fs::create_dir_all(&upload_dir).await.unwrap();

    let mut cfg = Config::for_test(db_url.clone(), upload_dir);
    cfg.auth_rate_limit_per_minute = 300;
    cfg.write_rate_limit_per_minute = 300;
    cfg.rate_limit_per_minute = 500;

    let pool = create_pool(&db_url).await.expect("connect test db");
    run_migrations(&pool).await.expect("run migrations");
    sqlx::query(
        "TRUNCATE TABLE agent_leads, property_price_history, agent_reviews, property_shares, push_subscriptions, chat_reports, user_blocks, chat_messages, chat_rooms, security_audit_logs, property_reports, inquiry_replies, notifications, saved_searches, email_verification_tokens, contact_inquiries, favorites, properties, password_reset_tokens, refresh_tokens, subscriptions, users RESTART IDENTITY CASCADE",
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

async fn req_raw(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, String) {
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
    let headers = resp.headers().clone();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes).to_string();
    (status, headers, text)
}

async fn req_json(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, _, text) = req_raw(app, method, uri, token, body).await;
    let val = serde_json::from_str(&text).unwrap_or_else(|_| json!({ "raw": text }));
    (status, val)
}

async fn register_user(app: &axum::Router, email: &str, name: &str) -> (String, String) {
    let (st, v) = req_json(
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
    assert_eq!(st, StatusCode::CREATED, "register failed: {v}");
    let token = v["data"]["access_token"].as_str().unwrap().to_string();
    let id = v["data"]["user"]["id"].as_str().unwrap().to_string();
    (token, id)
}

fn sample_property_body(name: &str, province: &str, intent: &str, pt: i16, price: i64, lat: f64, lng: f64) -> Value {
    json!({
        "name": name,
        "property_type": pt,
        "listing_intent": intent,
        "status": 1,
        "price": price,
        "property_size": 120.0,
        "bedrooms": 3,
        "bathrooms": 2,
        "province": province,
        "district": "วัฒนา",
        "latitude": lat,
        "longitude": lng
    })
}

#[tokio::test]
#[serial]
async fn transit_filter_price_history_and_similar_properties() {
    let (app, _) = setup_app().await;
    let (seller_tok, _) = register_user(&app, "seller@v25.test", "Seller V25").await;

    // 1. Transit station reference endpoint
    let (st, stations) = req_json(&app, "GET", "/api/v1/reference/transit-stations", None, None).await;
    assert_eq!(st, StatusCode::OK);
    let arr = stations["data"].as_array().unwrap();
    assert!(arr.len() >= 30);
    assert!(arr.iter().any(|s| s["code"] == "BTS_E5"));

    // 2. Create 3 listings: Sukhumvit condo near BTS Phrom Phong, Bangkok house, Chiang Mai condo, plus rent listing
    let (st1, p1) = req_json(
        &app,
        "POST",
        "/api/v1/properties",
        Some(&seller_tok),
        Some(sample_property_body("Phrom Phong Loft", "กรุงเทพมหานคร", "sale", 3, 10_000_000, 13.7307, 100.5698)),
    )
    .await;
    assert_eq!(st1, StatusCode::CREATED);
    let p1_id = p1["data"]["id"].as_str().unwrap().to_string();

    let (_, _) = req_json(
        &app,
        "POST",
        "/api/v1/properties",
        Some(&seller_tok),
        Some(sample_property_body("Sukhumvit Villa", "กรุงเทพมหานคร", "sale", 3, 10_500_000, 13.7350, 100.5710)),
    )
    .await;
    let (_, _) = req_json(
        &app,
        "POST",
        "/api/v1/properties",
        Some(&seller_tok),
        Some(sample_property_body("Chiang Mai Retreat", "เชียงใหม่", "sale", 3, 9_800_000, 18.7961, 98.9675)),
    )
    .await;
    let (_, _) = req_json(
        &app,
        "POST",
        "/api/v1/properties",
        Some(&seller_tok),
        Some(sample_property_body("Bangkok Rental", "กรุงเทพมหานคร", "rent", 3, 35_000, 13.7308, 100.5699)),
    )
    .await;

    // 3. Transit radius filter around BTS_E5 (1.5 km) excludes Chiang Mai
    let (st_t, res_t) = req_json(
        &app,
        "GET",
        "/api/v1/properties?transit_station=BTS_E5&radius_km=1.5",
        None,
        None,
    )
    .await;
    assert_eq!(st_t, StatusCode::OK);
    let names: Vec<&str> = res_t["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Phrom Phong Loft"));
    assert!(names.contains(&"Sukhumvit Villa"));
    assert!(!names.contains(&"Chiang Mai Retreat"));

    // Unknown transit station returns empty list safely
    let (st_u, res_u) = req_json(
        &app,
        "GET",
        "/api/v1/properties?transit_station=UNKNOWN_999&radius_km=5",
        None,
        None,
    )
    .await;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(res_u["data"].as_array().unwrap().len(), 0);

    // Raw map radius filter
    let (st_r, res_r) = req_json(
        &app,
        "GET",
        "/api/v1/properties?center_lat=18.7961&center_lng=98.9675&radius_km=3",
        None,
        None,
    )
    .await;
    assert_eq!(st_r, StatusCode::OK);
    assert_eq!(res_r["data"].as_array().unwrap().len(), 1);
    assert_eq!(res_r["data"][0]["name"], "Chiang Mai Retreat");

    // 4. Price history records initial point, updates on price change, and skips duplicate on same price
    let (st_h1, h1) = req_json(
        &app,
        "GET",
        &format!("/api/v1/properties/{p1_id}/price-history"),
        None,
        None,
    )
    .await;
    assert_eq!(st_h1, StatusCode::OK);
    assert_eq!(h1["data"].as_array().unwrap().len(), 1);

    let (st_up1, _) = req_json(
        &app,
        "PUT",
        &format!("/api/v1/properties/{p1_id}"),
        Some(&seller_tok),
        Some(sample_property_body("Phrom Phong Loft", "กรุงเทพมหานคร", "sale", 3, 9_500_000, 13.7307, 100.5698)),
    )
    .await;
    assert_eq!(st_up1, StatusCode::OK);

    // Unchanged price update should NOT append a new history row
    let (st_up2, _) = req_json(
        &app,
        "PUT",
        &format!("/api/v1/properties/{p1_id}"),
        Some(&seller_tok),
        Some(sample_property_body("Phrom Phong Loft Renovated", "กรุงเทพมหานคร", "sale", 3, 9_500_000, 13.7307, 100.5698)),
    )
    .await;
    assert_eq!(st_up2, StatusCode::OK);

    let (_, h2) = req_json(
        &app,
        "GET",
        &format!("/api/v1/properties/{p1_id}/price-history"),
        None,
        None,
    )
    .await;
    let pts = h2["data"].as_array().unwrap();
    assert_eq!(pts.len(), 2);
    assert_eq!(pts[0]["price"], 10_000_000);
    assert_eq!(pts[1]["price"], 9_500_000);

    // 5. Similar properties exclude self & match intent, prioritizing Bangkok condo
    let (st_s, sim) = req_json(
        &app,
        "GET",
        &format!("/api/v1/properties/{p1_id}/similar?limit=4"),
        None,
        None,
    )
    .await;
    assert_eq!(st_s, StatusCode::OK);
    let sim_arr = sim["data"].as_array().unwrap();
    assert_eq!(sim_arr.len(), 2);
    assert_eq!(sim_arr[0]["name"], "Sukhumvit Villa");
    assert!(sim_arr.iter().all(|p| p["listing_intent"] == "sale"));
}

#[tokio::test]
#[serial]
async fn verified_agent_reviews_and_crm_idor_plus_ics() {
    let (app, pool) = setup_app().await;
    let (agent_tok, agent_id) = register_user(&app, "agent@v25.test", "Agent V25").await;
    // Adding customers to the CRM is for agents
    sqlx::query("UPDATE users SET role = 'agent' WHERE id = $1::uuid")
        .bind(&agent_id)
        .execute(&pool)
        .await
        .unwrap();
    let (stranger_tok, _) = register_user(&app, "stranger@v25.test", "Stranger V25").await;
    let (buyer_tok, _) = register_user(&app, "buyer@v25.test", "Buyer V25").await;

    let (st_p, prop) = req_json(
        &app,
        "POST",
        "/api/v1/properties",
        Some(&agent_tok),
        Some(sample_property_body("Agent Tower Condo", "กรุงเทพมหานคร", "sale", 3, 6_000_000, 13.7307, 100.5698)),
    )
    .await;
    assert_eq!(st_p, StatusCode::CREATED);
    let prop_id = prop["data"]["id"].as_str().unwrap().to_string();

    // Self-review blocked (400)
    let (st_self, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/agents/{agent_id}/reviews"),
        Some(&agent_tok),
        Some(json!({ "rating": 5, "comment": "I am great" })),
    )
    .await;
    assert_eq!(st_self, StatusCode::BAD_REQUEST);

    // Stranger without chat/inquiry blocked (403)
    let (st_str, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/agents/{agent_id}/reviews"),
        Some(&stranger_tok),
        Some(json!({ "rating": 1, "comment": "Fake review" })),
    )
    .await;
    assert_eq!(st_str, StatusCode::FORBIDDEN);

    // Buyer submits inquiry with appointment date -> unlocks verified interaction
    let (st_inq, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/properties/{prop_id}/inquiries"),
        Some(&buyer_tok),
        Some(json!({
            "name": "Buyer V25",
            "email": "buyer@v25.test",
            "phone": "0891234567",
            "message": "Interested in viewing",
            "preferred_date": "2027-02-14",
            "preferred_time": "14:00 - 15:00"
        })),
    )
    .await;
    assert_eq!(st_inq, StatusCode::CREATED);

    // Now buyer can review (201) and update existing review
    let (st_rev1, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/agents/{agent_id}/reviews"),
        Some(&buyer_tok),
        Some(json!({ "property_id": prop_id, "rating": 4, "comment": "Good communication" })),
    )
    .await;
    assert_eq!(st_rev1, StatusCode::CREATED);

    let (st_rev2, _) = req_json(
        &app,
        "POST",
        &format!("/api/v1/agents/{agent_id}/reviews"),
        Some(&buyer_tok),
        Some(json!({ "property_id": prop_id, "rating": 5, "comment": "Excellent follow-up!" })),
    )
    .await;
    assert_eq!(st_rev2, StatusCode::CREATED);

    let (st_ag, ag) = req_json(&app, "GET", &format!("/api/v1/agents/{agent_id}"), None, None).await;
    assert_eq!(st_ag, StatusCode::OK);
    assert_eq!(ag["data"]["agent"]["review_count"], 1);
    assert_eq!(ag["data"]["agent"]["avg_rating"], 5.0);

    // CRM Lead CRUD & IDOR isolation
    let (st_bad_stage, _) = req_json(
        &app,
        "POST",
        "/api/v1/crm/leads",
        Some(&agent_tok),
        Some(json!({ "contact_name": "Bad Stage", "stage": "hacked" })),
    )
    .await;
    assert_eq!(st_bad_stage, StatusCode::UNPROCESSABLE_ENTITY);

    let (st_lead, lead) = req_json(
        &app,
        "POST",
        "/api/v1/crm/leads",
        Some(&agent_tok),
        Some(json!({
            "property_id": prop_id,
            "contact_name": "VIP Client\r\nINJECTED:TRUE",
            "contact_phone": "0812345678",
            "stage": "new",
            "budget": 6200000,
            "notes": "Follow up next week",
            "next_follow_up": "2027-02-20"
        })),
    )
    .await;
    assert_eq!(st_lead, StatusCode::CREATED);
    let lead_id = lead["data"]["id"].as_str().unwrap().to_string();

    // Another user cannot PATCH or DELETE agent's lead (404 IDOR protection)
    let (st_idor_patch, _) = req_json(
        &app,
        "PATCH",
        &format!("/api/v1/crm/leads/{lead_id}"),
        Some(&stranger_tok),
        Some(json!({ "stage": "closed" })),
    )
    .await;
    assert_eq!(st_idor_patch, StatusCode::NOT_FOUND);

    let (st_idor_del, _) = req_json(
        &app,
        "DELETE",
        &format!("/api/v1/crm/leads/{lead_id}"),
        Some(&stranger_tok),
        None,
    )
    .await;
    assert_eq!(st_idor_del, StatusCode::NOT_FOUND);

    // Owner updates stage to negotiating
    let (st_ok_patch, patched) = req_json(
        &app,
        "PATCH",
        &format!("/api/v1/crm/leads/{lead_id}"),
        Some(&agent_tok),
        Some(json!({ "stage": "negotiating" })),
    )
    .await;
    assert_eq!(st_ok_patch, StatusCode::OK);
    assert_eq!(patched["data"]["stage"], "negotiating");

    // Calendar JSON includes both inquiry viewing and lead follow-up
    let (st_cal, cal) = req_json(&app, "GET", "/api/v1/crm/calendar", Some(&agent_tok), None).await;
    assert_eq!(st_cal, StatusCode::OK);
    let evs = cal["data"].as_array().unwrap();
    assert!(evs.len() >= 2);
    assert!(evs.iter().any(|e| e["source"] == "inquiry"));
    assert!(evs.iter().any(|e| e["source"] == "lead_follow_up"));

    // .ics export returns text/calendar with CRLF injection neutralized
    let (st_ics, hdrs, ics_body) = req_raw(
        &app,
        "GET",
        "/api/v1/crm/calendar.ics",
        Some(&agent_tok),
        None,
    )
    .await;
    assert_eq!(st_ics, StatusCode::OK);
    assert!(hdrs
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("text/calendar"));
    assert!(ics_body.starts_with("BEGIN:VCALENDAR\r\n"));
    assert!(!ics_body.contains("\r\nINJECTED:TRUE"));
    assert!(ics_body.contains("DTSTART:20270214T140000\r\n"));
    assert!(ics_body.ends_with("END:VCALENDAR\r\n"));
}
