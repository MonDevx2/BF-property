//! Asking whether listings are still available, the sitemap, and paid boosts.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use bf_property_api::config::BoostSale;
use bf_property_api::services::listing_check_service;
use common::{start, Account, App};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use serial_test::serial;
use tower::ServiceExt;

async fn approve_all(app: &App) {
    sqlx::query("UPDATE properties SET review_status = 'approved'").execute(&app.pool).await.unwrap();
}

async fn days_pass(app: &App, days: i32) {
    sqlx::query(
        "UPDATE properties SET confirmed_at = confirmed_at - make_interval(days => $1),
                asked_at = asked_at - make_interval(days => $1)",
    )
    .bind(days)
    .execute(&app.pool)
    .await
    .unwrap();
}

async fn send_slip(app: &App, who: &Account, order: &str, picture: Vec<u8>) -> (StatusCode, Value) {
    let mut body = b"--cut\r\nContent-Disposition: form-data; name=\"slip\"; filename=\"s.png\"\r\nContent-Type: image/png\r\n\r\n".to_vec();
    body.extend(picture);
    body.extend(b"\r\n--cut--\r\n");
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/boost-orders/{order}/slip"))
        .header("Authorization", format!("Bearer {}", who.token))
        .header("Content-Type", "multipart/form-data; boundary=cut")
        .body(Body::from(body))
        .unwrap();
    let resp = app.router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn picture(shade: u8) -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(40, 80, image::Rgb([shade, 90, 200]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

#[tokio::test]
#[serial]
async fn owners_are_asked_and_silence_hides_the_listing() {
    let app = start(|_| {}).await;
    let seller = app.account("seller", "agent").await;
    let first = app.listing(&seller, "บ้านสวนนนทบุรี", 4_500_000).await;
    app.listing(&seller, "คอนโดลาดพร้าว", 2_500_000).await;
    approve_all(&app).await;
    let run = || listing_check_service::run(&app.pool, &app.mailer, 60);
    let page = format!("/properties/{}", first["slug"].as_str().unwrap());
    let confirm = format!("/properties/{}/still-available", first["id"].as_str().unwrap());

    run().await.unwrap();
    days_pass(&app, 61).await;
    listing_check_service::run(&app.pool, &app.mailer, 0).await.unwrap();
    app.outbox.clear();
    run().await.unwrap();
    run().await.unwrap();
    let mail = &app.outbox.wait_for(1).await[0];
    assert_eq!(mail.subject, "BF-property: ประกาศ 2 รายการยังว่างอยู่ไหม", "one mail for both");
    assert!(mail.text.contains("/my-properties"), "{}", mail.text);

    // One is answered, the other is not
    let (st, v) = app.req("POST", &confirm, Some(&seller), None).await;
    assert_eq!((st, v["data"]["asked_at"].is_null()), (StatusCode::OK, true), "{v}");
    days_pass(&app, 15).await;
    app.outbox.clear();
    run().await.unwrap();
    assert_eq!(app.outbox.wait_for(1).await[0].subject, "BF-property: ซ่อนประกาศแล้ว: คอนโดลาดพร้าว");
    let (st, _) = app.req("GET", &page, None, None).await;
    assert_eq!(st, StatusCode::OK);
    let (_, v) = app.req("GET", "/properties", None, None).await;
    assert_eq!(v["meta"]["total"], 1, "{v}");

    // The answer brings it back
    let (_, v) = app.req("GET", "/properties/mine", Some(&seller), None).await;
    let hidden = v["data"].as_array().unwrap().iter().find(|p| p["status"] == 4).unwrap();
    assert!(hidden["asked_at"].is_string());
    let url = format!("/properties/{}/still-available", hidden["id"].as_str().unwrap());
    let buyer = app.account("buyer", "user").await;
    let (st, _) = app.req("POST", &url, Some(&buyer), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (_, v) = app.req("POST", &url, Some(&seller), None).await;
    assert_eq!(v["data"]["status"], 1);
    let (_, v) = app.req("GET", "/properties/sitemap", None, None).await;
    assert_eq!(v["data"].as_array().unwrap().len(), 2, "{v}");

    // A listing the owner made private stays private
    let private = json!({ "status": 4 });
    let id = first["id"].as_str().unwrap();
    app.req("PATCH", &format!("/properties/{id}/status"), Some(&seller), Some(private)).await;
    let (_, v) = app.req("POST", &confirm, Some(&seller), None).await;
    assert_eq!(v["data"]["status"], 4);
    let (_, v) = app.req("GET", "/properties/sitemap", None, None).await;
    assert_eq!(v["data"].as_array().unwrap().len(), 1, "{v}");
}

#[tokio::test]
#[serial]
async fn a_boost_starts_after_an_admin_checked_the_slip() {
    let app = start(|c| {
        c.boost_sale = Some(BoostSale { promptpay_id: "0812345678".into(), price: 199 });
    })
    .await;
    let admin = app.account("admin", "admin").await;
    let seller = app.account("seller", "user").await;
    let home = app.listing(&seller, "บ้านสวนนนทบุรี", 4_500_000).await;
    let other = app.listing(&seller, "คอนโดลาดพร้าว", 2_500_000).await;
    approve_all(&app).await;
    let id = home["id"].as_str().unwrap();
    let (_, v) = app.req("GET", "/system/status", None, None).await;
    assert_eq!(v["data"]["boost_price"], 199);

    let (st, _) = app.req("POST", &format!("/properties/{id}/boost"), Some(&seller), Some(json!({ "is_featured": true }))).await;
    assert_eq!(st, StatusCode::CONFLICT, "no free way around the payment");
    let (st, v) = app.req("POST", &format!("/properties/{id}/boost-orders"), Some(&seller), None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(v["data"]["qr_payload"].as_str().unwrap().contains("5406199.00"), "{v}");
    let order = v["data"]["order"]["id"].as_str().unwrap().to_string();
    let (_, again) = app.req("POST", &format!("/properties/{id}/boost-orders"), Some(&seller), None).await;
    assert_eq!(again["data"]["order"]["id"], order.as_str(), "one open order for each listing");

    let (st, _) = send_slip(&app, &admin, &order, picture(1)).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "someone else's order");
    let (st, v) = send_slip(&app, &seller, &order, picture(1)).await;
    assert_eq!((st, &v["data"]["status"]), (StatusCode::OK, &json!("checking")), "{v}");
    let (st, _) = app.req("DELETE", &format!("/boost-orders/{order}"), Some(&seller), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "the money may be on its way");

    // Turned down, then sent again and approved
    let decide = format!("/admin/boost-orders/{order}");
    let (st, _) = app.req("PATCH", &decide, Some(&seller), Some(json!({ "approve": true }))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = app.req("PATCH", &decide, Some(&admin), Some(json!({ "approve": false }))).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "the owner needs a reason");
    let (_, v) = app.req("GET", "/admin/boost-orders", Some(&admin), None).await;
    assert!(v["data"][0]["slip"].as_str().unwrap().starts_with("data:image/jpeg;base64,"));
    app.outbox.clear();
    let no = json!({ "approve": false, "note": "ยอดไม่ตรง" });
    let (st, _) = app.req("PATCH", &decide, Some(&admin), Some(no)).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(app.outbox.wait_for(1).await[0].text.contains("ยอดไม่ตรง"));
    send_slip(&app, &seller, &order, picture(2)).await;
    let (st, _) = app.req("PATCH", &decide, Some(&admin), Some(json!({ "approve": true }))).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _) = app.req("PATCH", &decide, Some(&admin), Some(json!({ "approve": true }))).await;
    assert_eq!(st, StatusCode::CONFLICT, "one payment, one boost");
    let days: f64 = sqlx::query_scalar(
        "SELECT (EXTRACT(EPOCH FROM featured_until - NOW()) / 86400)::float8 FROM properties WHERE is_featured",
    )
    .fetch_one(&app.pool)
    .await
    .unwrap();
    assert!((6.9..=7.0).contains(&days), "{days}");

    // The same slip does not pay twice
    let url = format!("/properties/{}/boost-orders", other["id"].as_str().unwrap());
    let (_, v) = app.req("POST", &url, Some(&seller), None).await;
    let second = v["data"]["order"]["id"].as_str().unwrap().to_string();
    let (st, _) = send_slip(&app, &seller, &second, picture(2)).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, _) = app.req("DELETE", &format!("/boost-orders/{second}"), Some(&seller), None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
}

#[tokio::test]
#[serial]
async fn boosts_stay_free_for_agents_without_a_promptpay_id() {
    let app = start(|_| {}).await;
    let agent = app.account("agent", "agent").await;
    let home = app.listing(&agent, "บ้านสวนนนทบุรี", 4_500_000).await;
    approve_all(&app).await;
    let id = home["id"].as_str().unwrap();
    let (_, v) = app.req("GET", "/system/status", None, None).await;
    assert!(v["data"]["boost_price"].is_null());
    let (st, _) = app.req("POST", &format!("/properties/{id}/boost-orders"), Some(&agent), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, v) = app.req("POST", &format!("/properties/{id}/boost"), Some(&agent), Some(json!({ "is_featured": true }))).await;
    assert_eq!((st, &v["data"]["is_featured"]), (StatusCode::OK, &json!(true)));
}
