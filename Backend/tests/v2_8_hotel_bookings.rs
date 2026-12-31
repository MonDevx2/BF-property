//! Hotel search and booking, against a small stand-in for BFhotel's partner API.

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use bf_property_api::config::Config;
use bf_property_api::db::{create_pool, run_migrations};
use bf_property_api::services::chat_hub::ChatHub;
use bf_property_api::services::exchange_rate_service::ExchangeRateService;
use bf_property_api::services::hotel_booking_service::sync;
use bf_property_api::services::hotel_client::HotelClient;
use bf_property_api::utils::mailer::Mailer;
use bf_property_api::{build_router, AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use serial_test::serial;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;
use uuid::Uuid;

const KEY: &str = "stand-in-partner-key-of-32-chars!";

#[derive(Default)]
struct HotelState {
    bookings: Vec<Value>,
    /// Book, then answer 502 as the gateway does when the answer gets lost
    lose_answers: bool,
    down: bool,
    slips: Vec<Value>,
}
type Shared = Arc<Mutex<HotelState>>;
type Reply = (StatusCode, Json<Value>);

fn ok(v: Value) -> Reply {
    (StatusCode::OK, Json(v))
}

fn no(status: StatusCode, message: &str) -> Reply {
    (status, Json(json!({ "message": message })))
}

/// The hotel's clock always moves on, so that every change is newer than the last one.
fn now() -> String {
    std::thread::sleep(std::time::Duration::from_millis(2));
    chrono::Utc::now().to_rfc3339()
}

fn room() -> Value {
    json!({ "id": 7, "name": "ห้องดีลักซ์", "nameEn": "Deluxe", "description": "วิวสวน", "basePrice": 1500.00,
            "maxAdults": 2, "maxChildren": 1, "sizeSqm": 32, "bedType": "KING", "photoUrl": null, "amenities": ["Wi-Fi"] })
}

async fn book(State(s): State<Shared>, Json(r): Json<Value>) -> Reply {
    let mut s = s.lock().unwrap();
    if s.down {
        return no(StatusCode::BAD_GATEWAY, "down");
    }
    if r["expectedTotal"] != json!(3210.5) {
        return no(StatusCode::CONFLICT, "ราคาห้องเปลี่ยน");
    }
    if let Some(b) = s
        .bookings
        .iter()
        .find(|b| b["partnerReference"] == r["partnerReference"])
    {
        return ok(b.clone());
    }
    let b = json!({
        "confirmationCode": format!("BF-{}", s.bookings.len() + 1), "partnerReference": r["partnerReference"], "status": "PENDING",
        "roomTypeId": 7, "roomTypeName": "ห้องดีลักซ์", "roomTypeNameEn": "Deluxe",
        "checkInDate": r["checkInDate"], "checkOutDate": r["checkOutDate"], "nights": 2, "adults": r["adults"], "children": r["children"],
        "totalAmount": 3210.50, "paidAmount": 0, "refundedAmount": 0, "balanceDue": 3210.50, "depositDue": 963.15,
        "depositDueAt": "2027-01-01T10:00:00Z", "freeCancelUntil": "2027-01-28", "lateCancelFeePercent": 50, "noShowFeePercent": 100,
        "cancellable": true, "closeReason": null, "payments": [], "refunds": [], "updatedAt": now()
    });
    s.bookings.push(b.clone());
    if s.lose_answers {
        return no(StatusCode::BAD_GATEWAY, "lost");
    }
    ok(b)
}

fn change(s: &Shared, code: &str, patch: Value) -> Value {
    let mut s = s.lock().unwrap();
    let b = s
        .bookings
        .iter_mut()
        .find(|b| b["confirmationCode"] == code)
        .unwrap();
    for (k, v) in patch.as_object().unwrap() {
        b[k] = v.clone();
    }
    b["updatedAt"] = json!(now());
    b.clone()
}

/// Starts the stand-in and returns its address. It refuses calls without the right key, like BFhotel.
async fn start_hotel(shared: Shared) -> String {
    let api = Router::new()
        .route("/hotel", get(|| async {
            ok(json!({
                "hotel": { "name": "BFhotel", "address": "1 ถนนสุขุมวิท", "province": "กรุงเทพมหานคร", "phone": "02-000-0000",
                           "latitude": 13.7, "longitude": 100.5, "checkInTime": "14:00", "checkOutTime": "12:00" },
                "terms": { "depositPercent": 30, "holdHours": 24, "freeCancelDays": 3, "lateCancelFeePercent": 50, "noShowFeePercent": 100 },
                "roomTypes": [room()]
            }))
        }))
        .route("/availability", get(|Query(q): Query<HashMap<String, String>>| async move {
            if q["checkOut"] <= q["checkIn"] {
                return no(StatusCode::BAD_REQUEST, "วันที่เช็คเอาท์ต้องมากกว่าวันที่เช็คอิน");
            }
            assert_eq!(q["guests"], "2");
            ok(json!([{ "roomType": room(), "nights": 2, "availableRooms": 4, "averageNightlyRate": 1500.23,
                        "taxAmount": 210.04, "totalAmount": 3210.50, "depositAmount": 963.15 }]))
        }))
        .route("/reservations", post(book).get(|State(s): State<Shared>, Query(q): Query<HashMap<String, String>>| async move {
            let since = chrono::DateTime::parse_from_rfc3339(&q["updatedSince"]).unwrap();
            let s = s.lock().unwrap();
            if s.down {
                return no(StatusCode::BAD_GATEWAY, "down");
            }
            let mut found: Vec<&Value> = s.bookings.iter()
                .filter(|b| chrono::DateTime::parse_from_rfc3339(b["updatedAt"].as_str().unwrap()).unwrap() >= since)
                .collect();
            found.sort_by_key(|b| b["updatedAt"].as_str().unwrap().to_string());
            ok(json!(found))
        }))
        .route("/reservations/{code}", get(|State(s): State<Shared>, Path(code): Path<String>| async move {
            let s = s.lock().unwrap();
            if s.down {
                return no(StatusCode::BAD_GATEWAY, "down");
            }
            ok(s.bookings.iter().find(|b| b["confirmationCode"] == code).unwrap().clone())
        }))
        .route("/reservations/{code}/promptpay-qr", get(|Path(code): Path<String>| async move {
            ok(json!({ "confirmationCode": code, "promptPayId": "0812345678", "merchantName": "BFhotel", "amount": 963.15, "payload": "000201" }))
        }))
        .route("/reservations/{code}/slips", post(|State(s): State<Shared>, Path(code): Path<String>, Json(r): Json<Value>| async move {
            // The slip must show here even when the hotel does not count it as a change of the booking
            let mut s = s.lock().unwrap();
            s.slips.push(r.clone());
            let b = s.bookings.iter_mut().find(|b| b["confirmationCode"] == code).unwrap();
            b["payments"] = json!([{ "amount": r["amount"], "status": "PENDING", "sentAt": now() }]);
            ok(b.clone())
        }))
        .route("/reservations/{code}/cancellation-quote", get(|| async {
            ok(json!({ "cancellable": true, "paid": 963.15, "fee": 0, "refund": 963.15, "pendingSlips": 0 }))
        }))
        .route("/reservations/{code}/cancel", post(|State(s): State<Shared>, Path(code): Path<String>, Json(r): Json<Value>| async move {
            if r["expectedRefund"] != json!(963.15) {
                return no(StatusCode::CONFLICT, "ยอดคืนเงินเปลี่ยน");
            }
            ok(change(&s, &code, json!({ "status": "CANCELLED", "cancellable": false, "refunds": [{ "amount": 963.15, "status": "PENDING" }] })))
        }))
        .layer(axum::middleware::from_fn(|headers: HeaderMap, req: Request<Body>, next: axum::middleware::Next| async move {
            if headers.get("X-Partner-Key").is_none_or(|k| k != KEY) {
                return axum::response::IntoResponse::into_response(no(StatusCode::UNAUTHORIZED, "wrong key"));
            }
            next.run(req).await
        }))
        .with_state(shared);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/hotel", listener.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(listener, Router::new().nest("/hotel/api/v1/partner", api)).await
    });
    url
}

struct Setup {
    app: Router,
    pool: PgPool,
    hotel: Shared,
    client: HotelClient,
    mailer: Mailer,
}

impl Setup {
    async fn sync(&self) {
        sync(&self.pool, &self.client, &self.mailer).await.unwrap();
    }
}

async fn setup(key: Option<&str>) -> Setup {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://bfproperty:bfproperty@localhost:5432/bfproperty_test".to_string()
    });
    let hotel = Shared::default();
    let mut cfg = Config::for_test(db_url.clone(), std::env::temp_dir());
    if let Some(key) = key {
        cfg.bfhotel_api_url = Some(start_hotel(hotel.clone()).await);
        cfg.bfhotel_api_key = Some(key.to_string());
    }

    let pool = create_pool(&db_url).await.expect("connect test db");
    run_migrations(&pool).await.expect("run migrations");
    sqlx::query("TRUNCATE TABLE hotel_bookings, notifications, users RESTART IDENTITY CASCADE")
        .execute(&pool)
        .await
        .expect("truncate tables");
    sqlx::query("DELETE FROM system_settings WHERE key = 'hotel_sync_cursor'")
        .execute(&pool)
        .await
        .unwrap();

    let mailer = Mailer::from_config(&cfg);
    let client = HotelClient::from_config(&cfg);
    let state = AppState {
        pool: pool.clone(),
        mailer: mailer.clone(),
        exchange_rates: ExchangeRateService::new(),
        chat_hub: ChatHub::new(),
        config: cfg,
    };
    Setup {
        app: build_router(state),
        pool,
        hotel,
        client,
        mailer,
    }
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn req(
    app: &Router,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(format!("/api/v1{uri}"));
    if !token.is_empty() {
        builder = builder.header("Authorization", format!("Bearer {token}"));
    }
    let payload = match body {
        Some(v) => {
            builder = builder.header("Content-Type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    send(app, builder.body(payload).unwrap()).await
}

async fn sign_up(app: &Router, name: &str) -> String {
    let body = json!({ "email": format!("{name}@v28.test"), "password": "Password123!", "display_name": name });
    let (st, v) = req(app, "POST", "/auth/register", "", Some(body)).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    v["data"]["access_token"].as_str().unwrap().to_string()
}

fn form(id: Uuid) -> Value {
    json!({ "id": id, "room_type_id": 7, "check_in_date": "2027-02-01", "check_out_date": "2027-02-03", "adults": 2,
            "first_name": "สมชาย", "last_name": "ใจดี", "email": "somchai@v28.test", "phone": "0812345678", "expected_total": 3210.5 })
}

async fn kinds(app: &Router, token: &str) -> Vec<String> {
    let (_, v) = req(app, "GET", "/notifications", token, None).await;
    v["data"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["kind"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[serial]
async fn hotels_are_off_until_they_are_configured() {
    let s = setup(None).await;
    let (st, _) = req(&s.app, "GET", "/hotels", "", None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (_, v) = req(&s.app, "GET", "/system/status", "", None).await;
    assert_eq!(v["data"]["hotels_enabled"], false);
}

#[tokio::test]
#[serial]
async fn anyone_can_search_but_only_members_can_book() {
    let s = setup(Some(KEY)).await;
    let (_, v) = req(&s.app, "GET", "/system/status", "", None).await;
    assert_eq!(v["data"]["hotels_enabled"], true);

    let (st, v) = req(&s.app, "GET", "/hotels", "", None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["data"]["hotel"]["check_in_time"], "14:00");
    assert_eq!(v["data"]["terms"]["deposit_percent"], 30);
    assert_eq!(v["data"]["room_types"][0]["name_en"], "Deluxe");

    let (st, v) = req(
        &s.app,
        "GET",
        "/hotels/search?check_in=2027-02-01&check_out=2027-02-03&guests=2",
        "",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["data"][0]["total_amount"], 3210.5);
    assert_eq!(v["data"][0]["room_type"]["max_adults"], 2);

    let (st, v) = req(
        &s.app,
        "GET",
        "/hotels/search?check_in=2027-02-03&check_out=2027-02-03&guests=2",
        "",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"]["message"], "วันที่เช็คเอาท์ต้องมากกว่าวันที่เช็คอิน");

    let (st, _) = req(
        &s.app,
        "POST",
        "/hotel-bookings",
        "",
        Some(form(Uuid::new_v4())),
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    assert!(s.hotel.lock().unwrap().bookings.is_empty());
}

#[tokio::test]
#[serial]
async fn a_wrong_key_reads_as_the_hotel_not_answering() {
    let s = setup(Some("not-the-key")).await;
    let (st, v) = req(&s.app, "GET", "/hotels", "", None).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(v["error"]["code"], "SERVICE_UNAVAILABLE");
}

#[tokio::test]
#[serial]
async fn book_pay_and_cancel() {
    let s = setup(Some(KEY)).await;
    let guest = sign_up(&s.app, "guest").await;
    let other = sign_up(&s.app, "other").await;
    let id = Uuid::new_v4();

    let mut old_price = form(id);
    old_price["expected_total"] = json!(3000);
    let (st, _) = req(&s.app, "POST", "/hotel-bookings", &guest, Some(old_price)).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (_, v) = req(&s.app, "GET", "/hotel-bookings", &guest, None).await;
    assert_eq!(
        v["data"],
        json!([]),
        "a refused booking leaves nothing behind"
    );

    let (st, v) = req(&s.app, "POST", "/hotel-bookings", &guest, Some(form(id))).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(v["data"]["status"], "PENDING");
    assert_eq!(v["data"]["reservation"]["deposit_due"], 963.15);
    // Pressing the button twice
    let (_, again) = req(&s.app, "POST", "/hotel-bookings", &guest, Some(form(id))).await;
    assert_eq!(
        again["data"]["reservation"]["confirmation_code"],
        v["data"]["reservation"]["confirmation_code"]
    );
    assert_eq!(s.hotel.lock().unwrap().bookings.len(), 1);

    // Nobody else can see or touch it
    for (method, path, body) in [
        ("GET", "", None),
        ("GET", "/promptpay-qr", None),
        ("GET", "/cancellation-quote", None),
        (
            "POST",
            "/cancel",
            Some(json!({ "expected_refund": 963.15 })),
        ),
    ] {
        let (st, _) = req(
            &s.app,
            method,
            &format!("/hotel-bookings/{id}{path}"),
            &other,
            body,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{method} {path}");
    }
    let (st, _) = req(&s.app, "POST", "/hotel-bookings", &other, Some(form(id))).await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    let (_, v) = req(
        &s.app,
        "GET",
        &format!("/hotel-bookings/{id}/promptpay-qr"),
        &guest,
        None,
    )
    .await;
    assert_eq!(v["data"]["prompt_pay_id"], "0812345678");

    // The slip goes to the hotel as a JPEG, whatever was sent
    let mut png = Vec::new();
    image::DynamicImage::new_rgb8(40, 60)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let mut body = b"--x\r\nContent-Disposition: form-data; name=\"amount\"\r\n\r\n963.15\r\n--x\r\nContent-Disposition: form-data; name=\"slip\"; filename=\"s.png\"\r\nContent-Type: image/png\r\n\r\n".to_vec();
    body.extend(&png);
    body.extend(b"\r\n--x--\r\n");
    let slip = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/hotel-bookings/{id}/slips"))
        .header("Authorization", format!("Bearer {guest}"))
        .header("Content-Type", "multipart/form-data; boundary=x")
        .body(Body::from(body))
        .unwrap();
    let (st, v) = send(&s.app, slip).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["data"]["reservation"]["payments"][0]["status"], "PENDING");
    let sent = s.hotel.lock().unwrap().slips[0].clone();
    assert_eq!(sent["amount"], 963.15);
    assert!(sent["slipData"]
        .as_str()
        .unwrap()
        .starts_with("data:image/jpeg;base64,/9j/"));

    let (_, v) = req(
        &s.app,
        "GET",
        &format!("/hotel-bookings/{id}/cancellation-quote"),
        &guest,
        None,
    )
    .await;
    assert_eq!(v["data"]["refund"], 963.15);
    let cancel =
        |refund: f64| Some(json!({ "expected_refund": refund, "payout_details": "0812345678" }));
    let (st, _) = req(
        &s.app,
        "POST",
        &format!("/hotel-bookings/{id}/cancel"),
        &guest,
        cancel(1.0),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, v) = req(
        &s.app,
        "POST",
        &format!("/hotel-bookings/{id}/cancel"),
        &guest,
        cancel(963.15),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["data"]["status"], "CANCELLED");

    s.sync().await;
    assert!(
        kinds(&s.app, &guest).await.is_empty(),
        "guests are not told about what they did themselves"
    );
}

#[tokio::test]
#[serial]
async fn guests_hear_about_what_the_hotel_does() {
    let s = setup(Some(KEY)).await;
    let guest = sign_up(&s.app, "guest").await;
    let id = Uuid::new_v4();
    req(&s.app, "POST", "/hotel-bookings", &guest, Some(form(id))).await;

    let payment = |status: &str| json!({ "amount": 963.15, "status": status, "sentAt": now() });
    change(&s.hotel, "BF-1", json!({ "payments": [payment("FAILED")] }));
    s.sync().await;
    assert_eq!(kinds(&s.app, &guest).await, ["hotel_slip_rejected"]);

    change(
        &s.hotel,
        "BF-1",
        json!({ "status": "CONFIRMED", "payments": [payment("COMPLETED"), payment("FAILED")] }),
    );
    // Opening the booking first shows the change at once, and still only one notification follows
    let (_, v) = req(
        &s.app,
        "GET",
        &format!("/hotel-bookings/{id}"),
        &guest,
        None,
    )
    .await;
    assert_eq!(v["data"]["status"], "CONFIRMED");
    s.sync().await;
    s.sync().await;
    assert_eq!(
        kinds(&s.app, &guest).await,
        ["hotel_confirmed", "hotel_slip_rejected"]
    );

    change(
        &s.hotel,
        "BF-1",
        json!({ "status": "CANCELLED", "closeReason": "ห้องน้ำเสีย", "refunds": [{ "amount": 963.15, "status": "PENDING" }] }),
    );
    s.sync().await;
    change(
        &s.hotel,
        "BF-1",
        json!({ "refunds": [{ "amount": 963.15, "status": "COMPLETED" }] }),
    );
    s.sync().await;
    assert_eq!(
        kinds(&s.app, &guest).await,
        [
            "hotel_refunded",
            "hotel_cancelled",
            "hotel_confirmed",
            "hotel_slip_rejected"
        ]
    );

    // The last known state still shows while the hotel is down
    s.hotel.lock().unwrap().down = true;
    let (st, v) = req(
        &s.app,
        "GET",
        &format!("/hotel-bookings/{id}"),
        &guest,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["data"]["status"], "CANCELLED");
}

#[tokio::test]
#[serial]
async fn a_lost_answer_never_loses_or_doubles_a_booking() {
    let s = setup(Some(KEY)).await;
    let guest = sign_up(&s.app, "guest").await;
    let (id, never) = (Uuid::new_v4(), Uuid::new_v4());

    s.hotel.lock().unwrap().lose_answers = true;
    // The second try inside the same request finds the booking that the first one made
    let (st, v) = req(&s.app, "POST", "/hotel-bookings", &guest, Some(form(id))).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(s.hotel.lock().unwrap().bookings.len(), 1);

    s.hotel.lock().unwrap().down = true;
    let (st, _) = req(&s.app, "POST", "/hotel-bookings", &guest, Some(form(never))).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    let (_, v) = req(
        &s.app,
        "GET",
        &format!("/hotel-bookings/{never}"),
        &guest,
        None,
    )
    .await;
    assert_eq!(v["data"]["status"], "SENDING");

    // Forget the first booking's state, as if both answers had been lost
    sqlx::query("UPDATE hotel_bookings SET status = 'SENDING', reservation = NULL WHERE id = $1")
        .bind(id)
        .execute(&s.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE hotel_bookings SET sent_at = NOW() - INTERVAL '11 minutes'")
        .execute(&s.pool)
        .await
        .unwrap();
    // While the hotel cannot be asked, nothing is given up
    assert!(sync(&s.pool, &s.client, &s.mailer).await.is_err());
    let (_, v) = req(
        &s.app,
        "GET",
        &format!("/hotel-bookings/{never}"),
        &guest,
        None,
    )
    .await;
    assert_eq!(v["data"]["status"], "SENDING");

    s.hotel.lock().unwrap().down = false;
    s.sync().await;
    let (_, v) = req(&s.app, "GET", "/hotel-bookings", &guest, None).await;
    assert_eq!(v["data"][0]["status"], "FAILED");
    assert_eq!(v["data"][1]["status"], "PENDING");
    assert_eq!(
        kinds(&s.app, &guest).await,
        ["hotel_booking_failed", "hotel_booking_received"]
    );
}

#[tokio::test]
#[serial]
async fn an_account_holds_at_most_three_unpaid_rooms() {
    let s = setup(Some(KEY)).await;
    let guest = sign_up(&s.app, "guest").await;
    for _ in 0..3 {
        let (st, _) = req(
            &s.app,
            "POST",
            "/hotel-bookings",
            &guest,
            Some(form(Uuid::new_v4())),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
    }
    let (st, _) = req(
        &s.app,
        "POST",
        "/hotel-bookings",
        &guest,
        Some(form(Uuid::new_v4())),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(s.hotel.lock().unwrap().bookings.len(), 3);

    change(&s.hotel, "BF-1", json!({ "status": "CONFIRMED" }));
    s.sync().await;
    let (st, _) = req(
        &s.app,
        "POST",
        "/hotel-bookings",
        &guest,
        Some(form(Uuid::new_v4())),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
}
