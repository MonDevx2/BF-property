//! Deleting an account: the person's data is gone, and other people keep their side.

mod common;

use axum::http::StatusCode;
use common::start;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

#[tokio::test]
#[serial]
async fn personal_data_goes_and_the_other_side_stays() {
    let app = start(|_| {}).await;
    let seller = app.account("seller", "agent").await;
    let buyer = app.account("buyer", "user").await;
    app.account("admin", "admin").await;
    let home = app.listing(&seller, "บ้านสวนนนทบุรี", 4_500_000).await;
    let kept = app.listing(&buyer, "ห้องของผู้ซื้อ", 900_000).await;
    sqlx::query(
        "UPDATE properties SET address = '99/1 ซอยบ้านฉัน', detail = 'โทร 0812345678', latitude = 13.9,
                outside_images = '[{\"original\":\"/uploads/outside/a.jpg\",\"thumbnail\":\"/uploads/outside/a.jpg\"}]'
         WHERE owner_id = $1",
    )
    .bind(seller.id)
    .execute(&app.pool)
    .await
    .unwrap();
    let photo = app.config.upload_dir.join("outside/a.jpg");
    tokio::fs::create_dir_all(photo.parent().unwrap()).await.unwrap();
    tokio::fs::write(&photo, b"x").await.unwrap();

    let room = app.room(&buyer, &home).await;
    app.say(&buyer, &room, "ยังอยู่ไหมครับ").await;
    app.say(&seller, &room, "ยังอยู่ค่ะ").await;
    let ask = json!({ "name": "Seller S", "email": seller.email, "phone": "0812345678", "message": "ขอดูห้อง" });
    let (st, v) = app
        .req("POST", &format!("/properties/{}/inquiries", kept["id"].as_str().unwrap()), Some(&seller), Some(ask))
        .await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    app.req("POST", "/subscriptions", None, Some(json!({ "email": seller.email }))).await;
    sqlx::query(
        "INSERT INTO hotel_bookings (id, user_id, status, check_in_date, check_out_date, reservation)
         VALUES ($1, $2, 'CONFIRMED', CURRENT_DATE + 3, CURRENT_DATE + 5, $3)",
    )
    .bind(Uuid::new_v4())
    .bind(seller.id)
    .bind(json!({ "confirmation_code": "BF-777" }))
    .execute(&app.pool)
    .await
    .unwrap();

    let typo = json!({ "email": seller.email, "password": "Passwort123!" });
    app.req("POST", "/auth/login", None, Some(typo)).await;

    let wrong = json!({ "password": "not-this" });
    let (st, _) = app.req("POST", "/auth/delete-account", Some(&seller), Some(wrong)).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    app.outbox.clear();
    let right = json!({ "password": "Password123!" });
    let (st, v) = app.req("POST", "/auth/delete-account", Some(&seller), Some(right)).await;
    assert_eq!(st, StatusCode::NO_CONTENT, "{v}");

    // The person: signed out, unknown, and told by mail with the code of the open booking
    let (st, _) = app.req("GET", "/users/me", Some(&seller), None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let mail = &app.outbox.wait_for(1).await[0];
    assert_eq!((mail.to.as_str(), mail.subject.as_str()), (seller.email.as_str(), "BF-property: ลบบัญชีของคุณแล้ว"));
    assert!(mail.text.contains("BF-777"), "{}", mail.text);
    assert!(!photo.exists());
    for table in ["users", "properties", "contact_inquiries", "subscriptions", "security_audit_logs", "refresh_tokens"] {
        let rows: Vec<Value> = sqlx::query_scalar(&format!("SELECT to_jsonb(t) FROM {table} t"))
            .fetch_all(&app.pool)
            .await
            .unwrap();
        let text = serde_json::to_string(&rows).unwrap();
        for private in [seller.email.as_str(), "0812345678", "Seller S", "บ้านฉัน", "13.9", "a.jpg"] {
            assert!(!text.contains(private), "{table} still has {private}");
        }
    }

    let login = json!({ "email": seller.email, "password": "Password123!" });
    let (st, _) = app.req("POST", "/auth/login", None, Some(login)).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // The buyer: the chat is there, without the name, and nothing more can be sent
    let slug = home["slug"].as_str().unwrap();
    let (st, _) = app.req("GET", &format!("/properties/{slug}"), None, None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (_, v) = app.req("GET", "/chat/rooms", Some(&buyer), None).await;
    let seen = &v["data"]["rooms"][0];
    assert_eq!(seen["counterpart_name"], "บัญชีที่ลบแล้ว", "{v}");
    assert_eq!((&seen["is_blocked_by_counterpart"], &seen["is_blocked_by_me"]), (&json!(true), &json!(false)));
    let (_, v) = app.req("GET", &format!("/chat/rooms/{room}/messages"), Some(&buyer), None).await;
    assert!(v.to_string().contains("ยังอยู่ค่ะ"), "{v}");
    let (st, _) = app
        .req("POST", &format!("/chat/rooms/{room}/messages"), Some(&buyer), Some(json!({ "body": "ฮัลโหล" })))
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM hotel_bookings").fetch_one(&app.pool).await.unwrap();
    assert_eq!(left, 1, "the hotel's side of the booking");

    // The address is free again
    let again = json!({ "email": seller.email, "password": "Password123!", "display_name": "Back" });
    let (st, v) = app.req("POST", "/auth/register", None, Some(again)).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
}

#[tokio::test]
#[serial]
async fn the_only_admin_cannot_leave() {
    let app = start(|_| {}).await;
    let first = app.account("first", "admin").await;
    let password = || Some(json!({ "password": "Password123!" }));
    let (st, _) = app.req("POST", "/auth/delete-account", Some(&first), password()).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let second = app.account("second", "admin").await;
    let (st, _) = app.req("POST", "/auth/delete-account", Some(&first), password()).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (_, v) = app.req("GET", "/admin/users", Some(&second), None).await;
    assert_eq!(v["meta"]["total"].as_i64().or(v["data"]["total"].as_i64()), Some(1), "{v}");
}
