mod common;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use bf_property_api::services::{newsletter_service, push_service, role_service};
use chrono::{DateTime, Utc};
use common::{start, Browser};
use serde_json::json;
use serial_test::serial;
use std::sync::{Arc, Mutex};

type Calls = Arc<Mutex<Vec<(String, HeaderMap, Bytes)>>>;

/// A push service that takes everything, except for addresses that end with /gone
async fn push_service_stand_in() -> (String, Calls) {
    let calls: Calls = Arc::default();
    let app = axum::Router::new()
        .fallback(|State(calls): State<Calls>, uri: Uri, headers: HeaderMap, body: Bytes| async move {
            let path = uri.path().to_string();
            let gone = path.ends_with("/gone");
            calls.lock().unwrap().push((path, headers, body));
            if gone { StatusCode::GONE } else { StatusCode::CREATED }
        })
        .with_state(calls.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let host = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move { axum::serve(listener, app).await });
    (host, calls)
}

#[tokio::test]
#[serial]
async fn a_chat_message_reaches_the_sellers_browser() {
    let (host, calls) = push_service_stand_in().await;
    let app = start(|c| c.push_test_host = Some(host.clone())).await;
    let seller = app.account("seller", "agent").await;
    let buyer = app.account("buyer", "user").await;
    let home = app.listing(&seller, "บ้านริมคลอง", 3_000_000).await;
    let room = app.room(&buyer, &home).await;

    let browser = Browser::new();
    for path in ["phone", "gone"] {
        let body = browser.registration(&format!("http://{host}/{path}"));
        let (st, v) = app.req("POST", "/notifications/devices", Some(&seller), Some(body)).await;
        assert_eq!(st, StatusCode::CREATED, "{v}");
    }

    let pusher = push_service::Pusher::new(app.pool.clone(), &app.config).await.unwrap();
    app.say(&buyer, &room, "ยังว่างไหมครับ").await;
    assert_eq!(pusher.deliver_waiting().await.unwrap(), 1);
    assert_eq!(pusher.deliver_waiting().await.unwrap(), 0, "sent once only");

    let sent = calls.lock().unwrap().clone();
    assert_eq!(sent.len(), 2);
    let (_, headers, body) = sent.iter().find(|(p, ..)| p == "/phone").unwrap();
    assert_eq!(headers["content-encoding"], "aes128gcm");
    let (_, config) = app.req("GET", "/notifications/push-config", None, None).await;
    let key = config["data"]["web_public_key"].as_str().unwrap();
    assert!(headers["authorization"].to_str().unwrap().ends_with(&format!("k={key}")));
    let message = browser.read(body);
    assert_eq!(message["title"], "ข้อความใหม่จาก buyer");
    assert_eq!(message["body"], "ยังว่างไหมครับ");
    assert_eq!(message["link"], format!("/chat?room={room}"));

    // The browser that is gone was taken off the list
    let (_, devices) = app.req("GET", "/notifications/devices", Some(&seller), None).await;
    assert_eq!(devices["data"].as_array().unwrap().len(), 1);

    // The next person to sign in on the same browser takes it over
    let body = browser.registration(&format!("http://{host}/phone"));
    app.req("POST", "/notifications/devices", Some(&buyer), Some(body)).await;
    let (_, devices) = app.req("GET", "/notifications/devices", Some(&seller), None).await;
    assert_eq!(devices["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
#[serial]
async fn devices_that_cannot_be_reached_are_refused() {
    let app = start(|_| {}).await;
    let user = app.account("someone", "user").await;
    let browser = Browser::new();
    let mut no_keys = browser.registration("https://fcm.googleapis.com/fcm/send/1");
    no_keys["p256dh"] = json!("abc");
    for body in [
        browser.registration("https://bf-property.local/webpush/1"),
        browser.registration("http://127.0.0.1:8080/api/v1/system/status"),
        no_keys,
        // No Firebase key file on this server
        json!({ "platform": "android", "endpoint_or_token": "a-real-looking-token" }),
    ] {
        let (st, v) = app.req("POST", "/notifications/devices", Some(&user), Some(body)).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    }
    let (_, config) = app.req("GET", "/notifications/push-config", None, None).await;
    assert_eq!(config["data"]["mobile"], false);
}

#[tokio::test]
#[serial]
async fn the_reset_mail_has_a_link_in_the_readers_language() {
    let app = start(|c| c.web_base_url = "https://bf.example".into()).await;
    let user = app.account("reader", "user").await;
    let ask = || app.req("POST", "/auth/forgot-password", None, Some(json!({ "email": user.email })));

    let (st, v) = ask().await;
    assert_eq!(st, StatusCode::OK);
    assert!(!v.to_string().contains("token\":\""), "the token travels by mail only: {v}");
    let mail = &app.outbox.wait_for(1).await[0];
    assert_eq!((mail.to.as_str(), mail.subject.as_str()), (user.email.as_str(), "BF-property: ตั้งรหัสผ่านใหม่"));
    let token = mail.text.split("https://bf.example/auth/reset-password#token=").nth(1).unwrap();
    let token = token.split_whitespace().next().unwrap();

    let new = json!({ "token": token, "new_password": "Another-Pass-9" });
    let (st, v) = app.req("POST", "/auth/reset-password", None, Some(new.clone())).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (st, _) = app.req("POST", "/auth/reset-password", None, Some(new)).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "a link works once");

    app.outbox.clear();
    let login = json!({ "email": user.email, "password": "Another-Pass-9" });
    let (_, v) = app.req("POST", "/auth/login", None, Some(login)).await;
    let user = common::Account { token: v["data"]["access_token"].as_str().unwrap().into(), ..user };
    let (st, _) = app.req("PUT", "/users/me/locale", Some(&user), Some(json!({ "locale": "en" }))).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _) = app.req("PUT", "/users/me/locale", Some(&user), Some(json!({ "locale": "xx" }))).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    app.req("POST", "/auth/forgot-password", None, Some(json!({ "email": user.email }))).await;
    assert_eq!(app.outbox.wait_for(1).await[0].subject, "BF-property: Set a new password");
}

#[tokio::test]
#[serial]
async fn unread_chats_are_mailed_once_to_people_without_push() {
    let app = start(|_| {}).await;
    let seller = app.account("seller", "agent").await;
    let buyer = app.account("buyer", "user").await;
    let home = app.listing(&seller, "คอนโดใกล้รถไฟฟ้า", 2_000_000).await;
    let room = app.room(&buyer, &home).await;
    let later = || sqlx::query("UPDATE chat_messages SET created_at = created_at - INTERVAL '11 minutes'").execute(&app.pool);
    let mail = || push_service::mail_unread_chats(&app.pool, &app.mailer);

    app.say(&buyer, &room, "สวัสดีครับ").await;
    app.say(&buyer, &room, "ขอดูห้องวันเสาร์").await;
    assert_eq!(mail().await.unwrap(), 0, "they may still be reading");
    later().await.unwrap();
    assert_eq!(mail().await.unwrap(), 1);
    let first = &app.outbox.wait_for(1).await[0];
    assert_eq!((first.to.as_str(), first.subject.as_str()), (seller.email.as_str(), "BF-property: buyer ส่งข้อความถึงคุณ"));
    assert!(first.text.contains("2 ข้อความ") && first.text.contains(&format!("/chat?room={room}")));

    app.say(&buyer, &room, "ยังอยู่ไหมครับ").await;
    later().await.unwrap();
    assert_eq!(mail().await.unwrap(), 0, "the same run of unread messages");

    app.req("POST", &format!("/chat/rooms/{room}/read"), Some(&seller), None).await;
    sqlx::query("UPDATE chat_unread_mails SET sent_at = sent_at - INTERVAL '1 hour'").execute(&app.pool).await.unwrap();
    app.say(&buyer, &room, "ขอบคุณครับ").await;
    later().await.unwrap();
    assert_eq!(mail().await.unwrap(), 1, "a new run");

    // With push on, the phone tells them
    let device = Browser::new().registration("https://fcm.googleapis.com/fcm/send/seller");
    app.req("POST", "/notifications/devices", Some(&seller), Some(device)).await;
    sqlx::query("DELETE FROM chat_unread_mails").execute(&app.pool).await.unwrap();
    assert_eq!(mail().await.unwrap(), 0);
}

#[tokio::test]
#[serial]
async fn the_newsletter_goes_to_people_who_confirmed() {
    let app = start(|c| c.newsletter_weekday = Some(1)).await;
    let seller = app.account("seller", "agent").await;
    app.listing(&seller, "บ้านสวนนนทบุรี", 4_500_000).await;
    let monday: DateTime<Utc> = "2027-01-04T03:00:00Z".parse().unwrap();
    sqlx::query("UPDATE properties SET announced_at = $1").bind(monday).execute(&app.pool).await.unwrap();
    let issue = |at| newsletter_service::send_weekly_issue(&app.pool, &app.config, &app.mailer, at);
    let token_in = |text: &str, name: &str| {
        text.split(&format!("/newsletter#{name}=")).nth(1).unwrap().split_whitespace().next().unwrap().to_string()
    };

    for _ in 0..2 {
        let (st, _) = app.req("POST", "/subscriptions", None, Some(json!({ "email": "Fan@v29.test" }))).await;
        assert_eq!(st, StatusCode::CREATED);
    }
    let asked = app.outbox.wait_for(1).await;
    assert_eq!(asked[0].subject, "BF-property: ยืนยันการรับข่าวสาร");
    assert_eq!(issue(monday).await.unwrap(), 0, "not confirmed yet");

    let link = json!({ "token": token_in(&asked[0].text, "confirm") });
    let (st, _) = app.req("POST", "/subscriptions/unsubscribe", None, Some(link.clone())).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "each link does one thing");
    let (st, v) = app.req("POST", "/subscriptions/confirm", None, Some(link)).await;
    assert_eq!(st, StatusCode::OK, "{v}");

    app.outbox.clear();
    assert_eq!(issue(monday).await.unwrap(), 1);
    assert_eq!(issue(monday + chrono::Duration::hours(1)).await.unwrap(), 0, "once a week");
    let mail = &app.outbox.wait_for(1).await[0];
    assert!(mail.text.contains("บ้านสวนนนทบุรี (กรุงเทพมหานคร)\n4,500,000 บาท"), "{}", mail.text);

    let link = json!({ "token": token_in(&mail.text, "leave") });
    let (st, _) = app.req("POST", "/subscriptions/unsubscribe", None, Some(link)).await;
    assert_eq!(st, StatusCode::OK);
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM subscriptions").fetch_one(&app.pool).await.unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
#[serial]
async fn several_matching_searches_give_one_alert() {
    let app = start(|_| {}).await;
    let seller = app.account("seller", "agent").await;
    let fan = app.account("fan", "user").await;
    for (name, email) in [("คอนโดกรุงเทพ", true), ("ถูกกว่า 5 ล้าน", true), ("เงียบ ๆ", false)] {
        let body = json!({ "name": name, "filters": { "max_price": 5_000_000 }, "notify_email": email });
        app.req("POST", "/saved-searches", Some(&fan), Some(body)).await;
    }
    app.listing(&seller, "คอนโดลาดพร้าว", 2_500_000).await;
    let (_, v) = app.req("GET", "/notifications", Some(&fan), None).await;
    let items = v["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{v}");
    assert_eq!(items[0]["body"], "คอนโดลาดพร้าว (กรุงเทพมหานคร) ราคา 2,500,000 บาท");
}

#[tokio::test]
#[serial]
async fn the_first_admin_comes_from_the_command_line() {
    let app = start(|_| {}).await;
    let owner = app.account("owner", "user").await;
    let (st, _) = app.req("GET", "/admin/overview", Some(&owner), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert!(role_service::make_admin(&app.pool, "nobody@v29.test").await.is_err());
    role_service::make_admin(&app.pool, " OWNER@v29.test ").await.unwrap();
    let (st, _) = app.req("GET", "/admin/overview", Some(&owner), None).await;
    assert_eq!(st, StatusCode::OK);
}
