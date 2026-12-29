use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use bf_property_api::config::Config;
use bf_property_api::utils::mailer::Mailer;
use bf_property_api::{build_router, db, AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use serial_test::serial;
use std::path::PathBuf;
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> (axum::Router, sqlx::PgPool, PathBuf) {
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://bfproperty:bfproperty@localhost:5432/bfproperty".to_string());
    let upload_dir = std::env::temp_dir().join(format!("bf-prop-test-{}", Uuid::new_v4()));
    tokio::fs::create_dir_all(&upload_dir).await.unwrap();

    let pool = db::create_pool(&db_url).await.expect("Postgres must be running");
    db::run_migrations(&pool).await.expect("Migrations must succeed");

    // Clean tables for deterministic test runs
    sqlx::query(
        "TRUNCATE TABLE contact_inquiries, favorites, properties, password_reset_tokens, refresh_tokens, subscriptions, users RESTART IDENTITY CASCADE",
    )
    .execute(&pool)
    .await
    .unwrap();

    let config = Config::for_test(db_url, upload_dir.clone());
    let mailer = Mailer::from_config(&config);
    let state = AppState {
        pool: pool.clone(),
        config,
        mailer,
        exchange_rates: bf_property_api::services::exchange_rate_service::ExchangeRateService::new(),
    };
    (build_router(state), pool, upload_dir)
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = if let Some(b) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };

    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}

#[tokio::test]
#[serial]
async fn health_openapi_and_reference_endpoints() {
    let (app, _pool, upload_dir) = setup_app().await;

    let (st, body) = send_json(&app, Method::GET, "/health", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["status"], "ok");

    let (st, body) = send_json(&app, Method::GET, "/health/ready", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["status"], "ready");

    let (st, body) = send_json(&app, Method::GET, "/api/v1/system/status", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["maintenance"], false);

    let (st, body) = send_json(&app, Method::GET, "/api/v1/openapi.json", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["info"]["title"], "BF-property REST API");

    let (st, body) = send_json(&app, Method::GET, "/api/v1/reference/provinces", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 77);

    let (st, body) = send_json(&app, Method::GET, "/api/v1/reference/options", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["furniture"].as_array().unwrap().len(), 9);
    assert_eq!(body["data"]["central_services"].as_array().unwrap().len(), 5);

    let (st, body) =
        send_json(&app, Method::GET, "/api/v1/reference/exchange-rates", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["base"], "THB");
    assert_eq!(body["data"]["rates"]["THB"], 1.0);
    assert!(body["data"]["rates"]["USD"].as_f64().unwrap() > 0.0);
    assert!(body["data"]["rates"]["CNY"].as_f64().unwrap() > 0.0);
    assert!(body["data"]["thb_per_unit"]["USD"].as_f64().unwrap() > 0.0);

    let _ = tokio::fs::remove_dir_all(&upload_dir).await;
}

#[tokio::test]
#[serial]
async fn full_auth_property_favorite_inquiry_lifecycle() {
    let (app, _pool, upload_dir) = setup_app().await;

    // 1. Register owner
    let (st, owner_reg) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": "owner@example.com",
            "password": "Password123!",
            "display_name": "Owner One"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let owner_token = owner_reg["data"]["access_token"].as_str().unwrap().to_string();
    assert!(!owner_token.is_empty());
    let owner_refresh = owner_reg["data"]["refresh_token"].as_str().unwrap().to_string();

    // Duplicate register -> 409
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": "owner@example.com",
            "password": "Password123!",
            "display_name": "Owner Dup"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // Wrong password -> 401
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some(json!({ "email": "owner@example.com", "password": "wrong" })),
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // Refresh token rotation
    let (st, refreshed) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refresh_token": owner_refresh })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let owner_token = refreshed["data"]["access_token"].as_str().unwrap().to_string();
    let owner_refresh_2 = refreshed["data"]["refresh_token"].as_str().unwrap().to_string();

    // Old refresh token is revoked
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refresh_token": owner_refresh })),
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // 2. Register second user (buyer)
    let (st, buyer_reg) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": "buyer@example.com",
            "password": "Password123!",
            "display_name": "Buyer Two"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let buyer_token = buyer_reg["data"]["access_token"].as_str().unwrap().to_string();

    // 3. Update & get profile
    let (st, prof) = send_json(
        &app,
        Method::PUT,
        "/api/v1/users/me",
        Some(&owner_token),
        Some(json!({
            "display_name": "Owner Updated",
            "phone": "0891234567",
            "gender": 2,
            "birthday": "1995-05-20"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(prof["data"]["display_name"], "Owner Updated");
    assert_eq!(prof["data"]["birthday"], "1995-05-20");

    // 4. Upload PNG image via multipart
    let png_bytes: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52,
    ];
    let boundary = "----bfpropboundary";
    let mut mp_body = Vec::new();
    mp_body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"house.png\"\r\nContent-Type: image/png\r\n\r\n"
        )
        .as_bytes(),
    );
    mp_body.extend_from_slice(png_bytes);
    mp_body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let mp_req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/uploads/images?category=outside")
        .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(mp_body))
        .unwrap();
    let mp_res = app.clone().oneshot(mp_req).await.unwrap();
    assert_eq!(mp_res.status(), StatusCode::CREATED);
    let mp_json: Value = serde_json::from_slice(&mp_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let uploaded_url = mp_json["data"]["urls"][0]["original"].as_str().unwrap().to_string();
    assert!(uploaded_url.starts_with("/uploads/outside/"));

    // 5. Create property
    let (st, created) = send_json(
        &app,
        Method::POST,
        "/api/v1/properties",
        Some(&owner_token),
        Some(json!({
            "name": "Chiang Rai Modern House",
            "property_type": 1,
            "price": 3500000,
            "property_size": 120.0,
            "family_size": 2,
            "bedrooms": 3,
            "bathrooms": 2,
            "floors": 2,
            "parking_spaces": 2,
            "year_built": 2024,
            "detail": "Near Mae Fah Luang University",
            "latitude": 20.0449,
            "longitude": 99.8943,
            "address": "333 Phahonyothin Rd",
            "landmark": "MFU",
            "sub_district": "ท่าสุด",
            "district": "เมืองเชียงราย",
            "province": "เชียงราย",
            "zip_code": "57100",
            "furniture": ["เครื่องปรับอากาศ", "โซฟา"],
            "central_services": ["เจ้าหน้าที่รักษาความปลอดภัย"],
            "nearby_places": [{ "name": "MFU", "distance_meters": 500 }],
            "outside_images": [{ "original": uploaded_url, "thumbnail": uploaded_url }],
            "inside_images": []
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let prop_id = created["data"]["id"].as_str().unwrap().to_string();
    let prop_slug = created["data"]["slug"].as_str().unwrap().to_string();

    // 6. Public search & detail (increments view_count for non-owner)
    let (st, list) = send_json(
        &app,
        Method::GET,
        "/api/v1/properties?province=%E0%B9%80%E0%B8%8A%E0%B8%B5%E0%B8%A2%E0%B8%87%E0%B8%A3%E0%B8%B2%E0%B8%A2&min_price=1000000&max_price=5000000&bedrooms=3&has_furniture=true",
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["meta"]["total"], 1);

    let (st, detail) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/properties/{prop_slug}"),
        Some(&buyer_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(detail["data"]["view_count"], 1);

    // 7. Non-owner cannot edit/status/delete -> 403
    let (st, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/properties/{prop_id}/status"),
        Some(&buyer_token),
        Some(json!({ "status": 4 })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/v1/properties/{prop_id}"),
        Some(&buyer_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // 8. Favorite add/list/remove
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/favorites/{prop_id}"),
        Some(&buyer_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let (st, favs) = send_json(&app, Method::GET, "/api/v1/favorites", Some(&buyer_token), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(favs["meta"]["total"], 1);

    let (st, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/v1/favorites/{prop_id}"),
        Some(&buyer_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    // 9. Contact inquiry create & owner list
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/properties/{prop_id}/inquiries"),
        None,
        Some(json!({
            "name": "Interested Buyer",
            "email": "buyer@example.com",
            "phone": "0812223333",
            "message": "Can I visit tomorrow?"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let (st, inq_forbidden) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/properties/{prop_id}/inquiries"),
        Some(&buyer_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(inq_forbidden["error"]["code"], "FORBIDDEN");

    let (st, inqs) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/properties/{prop_id}/inquiries"),
        Some(&owner_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(inqs["data"].as_array().unwrap().len(), 1);

    // 10. Private status hides listing from public search & non-owner detail
    let (st, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/properties/{prop_id}/status"),
        Some(&owner_token),
        Some(json!({ "status": 4 })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, pub_list) = send_json(&app, Method::GET, "/api/v1/properties", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(pub_list["meta"]["total"], 0);

    let (st, _) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/properties/{prop_id}"),
        Some(&buyer_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    let (st, mine) = send_json(&app, Method::GET, "/api/v1/properties/mine", Some(&owner_token), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(mine["meta"]["total"], 1);

    // 11. Forgot & reset password + change password
    let (st, forgot) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/forgot-password",
        None,
        Some(json!({ "email": "owner@example.com" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let reset_tok = forgot["data"]["reset_token"].as_str().unwrap().to_string();

    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/reset-password",
        None,
        Some(json!({ "token": reset_tok, "new_password": "NewPassword456!" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Login with new password & change password
    let (st, login2) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some(json!({ "email": "owner@example.com", "password": "NewPassword456!" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let new_token = login2["data"]["access_token"].as_str().unwrap().to_string();

    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/api/v1/auth/change-password",
        Some(&new_token),
        Some(json!({ "current_password": "NewPassword456!", "new_password": "FinalPassword789!" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // 12. Newsletter subscription (idempotent)
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/subscriptions",
        None,
        Some(json!({ "email": "news@example.com" })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/subscriptions",
        None,
        Some(json!({ "email": "news@example.com" })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    // 13. Delete property & logout
    let (st, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/v1/properties/{prop_id}"),
        Some(&new_token),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/logout",
        Some(&new_token),
        Some(json!({ "refresh_token": owner_refresh_2 })),
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let _ = tokio::fs::remove_dir_all(&upload_dir).await;
}
