use bf_property_api::config::Config;
use bf_property_api::services::chat_hub::ChatHub;
use bf_property_api::utils::mailer::Mailer;
use bf_property_api::{build_router, db, AppState};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use serial_test::serial;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::{header, StatusCode};
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

async fn spawn_server() -> (String, String, PathBuf) {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://bfproperty:bfproperty@localhost:5432/bfproperty_test".to_string()
    });
    let upload_dir = std::env::temp_dir().join(format!("bf-chat-test-{}", Uuid::new_v4()));
    tokio::fs::create_dir_all(&upload_dir).await.unwrap();

    let pool = db::create_pool(&db_url)
        .await
        .expect("Postgres test DB must be running");
    db::run_migrations(&pool)
        .await
        .expect("Migrations must succeed");
    sqlx::query(
        "TRUNCATE TABLE push_subscriptions, chat_reports, user_blocks, chat_messages, chat_rooms, security_audit_logs, property_reports, inquiry_replies, notifications, saved_searches, email_verification_tokens, contact_inquiries, favorites, properties, password_reset_tokens, refresh_tokens, subscriptions, users RESTART IDENTITY CASCADE",
    )
    .execute(&pool)
    .await
    .unwrap();

    let config = Config::for_test(db_url, upload_dir.clone());
    let mailer = Mailer::from_config(&config);
    let state = AppState {
        pool,
        config,
        mailer,
        exchange_rates: bf_property_api::services::exchange_rate_service::ExchangeRateService::new(
        ),
        chat_hub: ChatHub::new(),
    };
    let app = build_router(state);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await;
    });
    (format!("http://{addr}"), format!("ws://{addr}"), upload_dir)
}

async fn next_json_event(
    rx: &mut (impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin),
) -> Value {
    let timeout = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            match rx.next().await {
                Some(Ok(Message::Text(txt))) => {
                    let v: Value = serde_json::from_str(&txt).unwrap();
                    return v;
                }
                Some(Ok(Message::Ping(_))) => continue,
                other => panic!("unexpected ws frame: {other:?}"),
            }
        }
    })
    .await;
    timeout.expect("timed out waiting for WS event")
}

async fn wait_for_type(
    rx: &mut (impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin),
    wanted: &str,
) -> Value {
    for _ in 0..8 {
        let ev = next_json_event(rx).await;
        if ev["type"] == wanted {
            return ev;
        }
    }
    panic!("did not receive WS event type={wanted}");
}

#[tokio::test]
#[serial]
async fn realtime_chat_two_party_ws_and_security() {
    let (http_base, ws_base, upload_dir) = spawn_server().await;
    let client = reqwest::Client::new();

    // Register seller, buyer, and outsider
    async fn reg(c: &reqwest::Client, base: &str, email: &str, name: &str) -> (String, String) {
        let r = c
            .post(format!("{base}/api/v1/auth/register"))
            .json(&json!({ "email": email, "password": "StrongPass1!", "display_name": name }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::CREATED);
        let b: Value = r.json().await.unwrap();
        (
            b["data"]["user"]["id"].as_str().unwrap().to_string(),
            b["data"]["access_token"].as_str().unwrap().to_string(),
        )
    }

    let (_seller_id, seller_tok) = reg(&client, &http_base, "seller@chat.test", "Seller").await;
    let (_buyer_id, buyer_tok) = reg(&client, &http_base, "buyer@chat.test", "Buyer").await;
    let (_other_id, other_tok) = reg(&client, &http_base, "outsider@chat.test", "Outsider").await;

    // Create public + private property
    let prop_res: Value = client
        .post(format!("{http_base}/api/v1/properties"))
        .bearer_auth(&seller_tok)
        .json(&json!({
            "name": "Chat Villa",
            "property_type": 1,
            "price": 5500000,
            "property_size": 70.0,
            "bedrooms": 3,
            "bathrooms": 2,
            "province": "กรุงเทพมหานคร"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let prop_id = prop_res["data"]["id"].as_str().unwrap();

    let hidden_res: Value = client
        .post(format!("{http_base}/api/v1/properties"))
        .bearer_auth(&seller_tok)
        .json(&json!({
            "name": "Hidden Villa",
            "property_type": 1,
            "status": 4,
            "price": 5500000,
            "property_size": 70.0,
            "bedrooms": 3,
            "bathrooms": 2,
            "province": "กรุงเทพมหานคร"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let hidden_id = hidden_res["data"]["id"].as_str().unwrap();

    // Seller cannot chat on own listing (400); hidden listing returns 404
    let self_chat = client
        .post(format!("{http_base}/api/v1/chat/rooms"))
        .bearer_auth(&seller_tok)
        .json(&json!({ "property_id": prop_id }))
        .send()
        .await
        .unwrap();
    assert_eq!(self_chat.status(), StatusCode::BAD_REQUEST);

    let hidden_chat = client
        .post(format!("{http_base}/api/v1/chat/rooms"))
        .bearer_auth(&buyer_tok)
        .json(&json!({ "property_id": hidden_id }))
        .send()
        .await
        .unwrap();
    assert_eq!(hidden_chat.status(), StatusCode::NOT_FOUND);

    // Buyer opens room
    let room_res: Value = client
        .post(format!("{http_base}/api/v1/chat/rooms"))
        .bearer_auth(&buyer_tok)
        .json(&json!({ "property_id": prop_id }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let room_id = room_res["data"]["id"].as_str().unwrap().to_string();

    // Outsider BOLA/IDOR checks
    assert_eq!(
        client
            .get(format!("{http_base}/api/v1/chat/rooms/{room_id}/messages"))
            .bearer_auth(&other_tok)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        client
            .post(format!("{http_base}/api/v1/chat/rooms/{room_id}/messages"))
            .bearer_auth(&other_tok)
            .json(&json!({ "body": "spy" }))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        client
            .post(format!("{http_base}/api/v1/chat/rooms/{room_id}/read"))
            .bearer_auth(&other_tok)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );

    // Helper to fetch single-use WS ticket
    async fn ticket(c: &reqwest::Client, base: &str, tok: &str) -> String {
        let r: Value = c
            .post(format!("{base}/api/v1/chat/ws-ticket"))
            .bearer_auth(tok)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        r["data"]["ticket"].as_str().unwrap().to_string()
    }

    // CSWSH check: evil Origin must be rejected with 403
    let evil_t = ticket(&client, &http_base, &buyer_tok).await;
    let mut evil_req = format!("{ws_base}/api/v1/chat/ws?ticket={evil_t}")
        .into_client_request()
        .unwrap();
    evil_req
        .headers_mut()
        .insert(header::ORIGIN, "https://evil.example".parse().unwrap());
    let evil_err = tokio_tungstenite::connect_async(evil_req)
        .await
        .unwrap_err();
    match evil_err {
        tokio_tungstenite::tungstenite::Error::Http(resp) => {
            assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        }
        other => panic!("expected 403 HTTP error on CSWSH, got {other:?}"),
    }

    // Connect Buyer & Seller over real TCP WebSockets
    let b_ticket = ticket(&client, &http_base, &buyer_tok).await;
    let (b_ws, _) =
        tokio_tungstenite::connect_async(format!("{ws_base}/api/v1/chat/ws?ticket={b_ticket}"))
            .await
            .unwrap();
    let (mut b_tx, mut b_rx) = b_ws.split();
    assert_eq!(next_json_event(&mut b_rx).await["type"], "connected");

    // Ticket replay MUST be rejected (401)
    let replay_err =
        tokio_tungstenite::connect_async(format!("{ws_base}/api/v1/chat/ws?ticket={b_ticket}"))
            .await
            .unwrap_err();
    match replay_err {
        tokio_tungstenite::tungstenite::Error::Http(resp) => {
            assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        }
        other => panic!("expected 401 HTTP error on ticket replay, got {other:?}"),
    }

    let s_ticket = ticket(&client, &http_base, &seller_tok).await;
    let (s_ws, _) =
        tokio_tungstenite::connect_async(format!("{ws_base}/api/v1/chat/ws?ticket={s_ticket}"))
            .await
            .unwrap();
    let (mut s_tx, mut s_rx) = s_ws.split();
    assert_eq!(next_json_event(&mut s_rx).await["type"], "connected");

    // Outsider WS send_message must return WS error event
    let o_ticket = ticket(&client, &http_base, &other_tok).await;
    let (o_ws, _) =
        tokio_tungstenite::connect_async(format!("{ws_base}/api/v1/chat/ws?ticket={o_ticket}"))
            .await
            .unwrap();
    let (mut o_tx, mut o_rx) = o_ws.split();
    assert_eq!(next_json_event(&mut o_rx).await["type"], "connected");
    o_tx.send(Message::Text(
        json!({ "type": "send_message", "room_id": room_id, "body": "hijack" })
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    let o_err = wait_for_type(&mut o_rx, "error").await;
    assert_eq!(o_err["code"], "FORBIDDEN");

    // Typing indicator Buyer -> Seller
    b_tx.send(Message::Text(
        json!({ "type": "typing", "room_id": room_id, "is_typing": true })
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    let typing_ev = wait_for_type(&mut s_rx, "typing").await;
    assert_eq!(typing_ev["is_typing"], true);

    // Real-time message Buyer -> BOTH Buyer & Seller
    b_tx.send(Message::Text(
        json!({ "type": "send_message", "room_id": room_id, "body": "สวัสดีครับ สนใจบ้านหลังนี้ครับ" })
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    let b_msg = wait_for_type(&mut b_rx, "message").await;
    let s_msg = wait_for_type(&mut s_rx, "message").await;
    assert_eq!(b_msg["message"]["body"], "สวัสดีครับ สนใจบ้านหลังนี้ครับ");
    assert_eq!(s_msg["message"]["body"], "สวัสดีครับ สนใจบ้านหลังนี้ครับ");

    // Mark read Seller -> Buyer gets read receipt
    s_tx.send(Message::Text(
        json!({ "type": "mark_read", "room_id": room_id })
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    let read_ev = wait_for_type(&mut b_rx, "read").await;
    assert_eq!(read_ev["room_id"], room_id);

    // Seller replies -> Buyer receives immediately
    s_tx.send(Message::Text(
        json!({ "type": "send_message", "room_id": room_id, "body": "ยินดีครับ นัดชมบ้านเสาร์นี้ได้ไหมครับ" })
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    let reply_ev = wait_for_type(&mut b_rx, "message").await;
    assert_eq!(reply_ev["message"]["body"], "ยินดีครับ นัดชมบ้านเสาร์นี้ได้ไหมครับ");

    // Confirm persisted in PostgreSQL
    let hist: Value = client
        .get(format!("{http_base}/api/v1/chat/rooms/{room_id}/messages"))
        .bearer_auth(&buyer_tok)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let arr = hist["data"].as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert!(arr[0]["read_at"].is_string());

    let _ = tokio::fs::remove_dir_all(&upload_dir).await;
}
