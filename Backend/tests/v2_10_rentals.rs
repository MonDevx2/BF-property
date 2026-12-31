//! Rental care: contracts, monthly bills, slips, repairs, and who may see them.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use bf_property_api::services::rental_bill_service::run;
use bf_property_api::services::rental_service::today;
use chrono::{Datelike, Duration, Months, NaiveDate};
use common::{start, Account, App};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use serial_test::serial;
use tower::ServiceExt;

fn picture(shade: u8) -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(40, 80, image::Rgb([shade, 90, 200]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

async fn raw(app: &App, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let resp = app.router.clone().oneshot(req).await.unwrap();
    let (status, headers) = (resp.status(), resp.headers().clone());
    (status, headers, resp.into_body().collect().await.unwrap().to_bytes().to_vec())
}

async fn send_form(app: &App, who: &Account, uri: &str, texts: &[(&str, &str)], files: &[(&str, &[u8])]) -> (StatusCode, Value) {
    let mut body = Vec::new();
    for (name, text) in texts {
        body.extend(format!("--cut\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{text}\r\n").bytes());
    }
    for (name, bytes) in files {
        body.extend(format!("--cut\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\n\r\n").bytes());
        body.extend(*bytes);
        body.extend(b"\r\n");
    }
    body.extend(b"--cut--\r\n");
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1{uri}"))
        .header("Authorization", format!("Bearer {}", who.token))
        .header("Content-Type", "multipart/form-data; boundary=cut")
        .body(Body::from(body))
        .unwrap();
    let (status, _, bytes) = raw(app, req).await;
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn download(app: &App, who: &Account, uri: &str) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let req = Request::builder()
        .uri(format!("/api/v1{uri}"))
        .header("Authorization", format!("Bearer {}", who.token))
        .body(Body::empty())
        .unwrap();
    raw(app, req).await
}

/// A contract whose bill day is `today`
fn terms(change: Value) -> Value {
    let mut terms = json!({
        "room": "ห้อง 204", "tenant_name": "สมชาย ใจดี", "tenant_phone": "0899999999", "rent": 8500, "deposit": 17000,
        "bill_day": 5, "days_to_pay": 5, "promptpay_id": "081-234-5678", "starts_on": "2026-01-05",
    });
    for (key, value) in change.as_object().unwrap() {
        terms[key] = value.clone();
    }
    terms
}

async fn rent_out(app: &App, owner: &Account, change: Value) -> String {
    let (st, v) = app.req("POST", "/rentals", Some(owner), Some(terms(change))).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    v["data"]["id"].as_str().unwrap().to_string()
}

async fn move_in(app: &App, owner: &Account, tenant: &Account, rental: &str) {
    let (st, v) = app.req("POST", &format!("/rentals/{rental}/invite"), Some(owner), None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let code = json!({ "code": v["data"]["code"] });
    let (st, v) = app.req("POST", "/rentals/invitations/accept", Some(tenant), Some(code)).await;
    assert_eq!(st, StatusCode::OK, "{v}");
}

/// The day on which the next bill of this rental is written
async fn next_bill_day(app: &App, owner: &Account, rental: &str) -> NaiveDate {
    let (_, v) = app.req("GET", &format!("/rentals/{rental}"), Some(owner), None).await;
    v["data"]["rental"]["next_bill_on"].as_str().unwrap().parse().unwrap()
}

async fn bills(app: &App, who: &Account, rental: &str) -> Vec<Value> {
    let (st, v) = app.req("GET", &format!("/rentals/{rental}"), Some(who), None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    v["data"]["bills"].as_array().unwrap().clone()
}

#[tokio::test]
#[serial]
async fn a_month_from_the_bill_to_the_receipt() {
    let app = start(|_| {}).await;
    let owner = app.account("owner", "user").await;
    let tenant = app.account("tenant", "user").await;
    let stranger = app.account("stranger", "admin").await;
    let rental = rent_out(&app, &owner, json!({})).await;
    let page = format!("/rentals/{rental}");

    // The invitation shows what it is for, works once, and not for the owner
    let (_, v) = app.req("POST", &format!("{page}/invite"), Some(&owner), None).await;
    let old = json!({ "code": v["data"]["code"] });
    let (_, v) = app.req("POST", &format!("{page}/invite"), Some(&owner), None).await;
    let code = json!({ "code": v["data"]["code"] });
    let (st, _) = app.req("POST", "/rentals/invitations/look", Some(&tenant), Some(old)).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "a new link replaces the old one");
    let (_, v) = app.req("POST", "/rentals/invitations/look", Some(&tenant), Some(code.clone())).await;
    assert_eq!((&v["data"]["room"], &v["data"]["owner_name"]), (&json!("ห้อง 204"), &json!("owner")), "{v}");
    let (st, _) = app.req("GET", &page, Some(&tenant), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "looking is not joining");
    let (st, _) = app.req("POST", "/rentals/invitations/accept", Some(&owner), Some(code.clone())).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    app.outbox.clear();
    let (st, v) = app.req("POST", "/rentals/invitations/accept", Some(&tenant), Some(code.clone())).await;
    assert_eq!((st, &v["data"]["is_owner"]), (StatusCode::OK, &json!(false)), "{v}");
    let mail = &app.outbox.to(&owner.email, 1).await[0];
    assert_eq!(mail.subject, "BF-property: ผู้เช่าเข้าร่วมแล้ว: ห้อง 204");
    let (st, _) = app.req("POST", "/rentals/invitations/accept", Some(&stranger), Some(code)).await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // Nothing before the bill day, one bill on it however often the clock runs
    let day = next_bill_day(&app, &owner, &rental).await;
    run(&app.pool, &app.mailer, day - Duration::days(1)).await.unwrap();
    assert!(bills(&app, &owner, &rental).await.is_empty());
    app.outbox.clear();
    run(&app.pool, &app.mailer, day).await.unwrap();
    run(&app.pool, &app.mailer, day).await.unwrap();
    let mine = bills(&app, &tenant, &rental).await;
    assert_eq!(mine.len(), 1, "{mine:#?}");
    assert_eq!((&mine[0]["status"], &mine[0]["total"]), (&json!("waiting"), &json!(8500)));
    assert_eq!(mine[0]["due_on"], (day + Duration::days(5)).to_string());
    let bill = format!("/rental-bills/{}", mine[0]["id"].as_str().unwrap());
    let mail = &app.outbox.to(&tenant.email, 1).await[0];
    assert!(mail.subject.contains("บิลค่าเช่ามาแล้ว") && mail.text.contains("8,500"), "{mail:?}");
    assert!(mail.text.contains(&format!("/rentals/bills/{}", mine[0]["id"].as_str().unwrap())), "{mail:?}");
    let (_, v) = app.req("GET", &bill, Some(&tenant), None).await;
    assert!(v["data"]["qr_payload"].as_str().unwrap().contains("54078500.00"), "{v}");
    let (_, v) = app.req("GET", "/rentals", Some(&owner), None).await;
    assert_eq!(v["data"]["items"][0]["open_bill"]["status"], "waiting", "{v}");

    // Only these two people, not even an admin
    for uri in [&page, &bill, &format!("{bill}/slip")] {
        let (st, _) = app.req("GET", uri, Some(&stranger), None).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{uri}");
        let (st, _) = app.req("GET", uri, None, None).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED, "{uri}");
    }
    let yes = json!({ "approve": true });
    let (st, _) = app.req("POST", &format!("{bill}/decide"), Some(&tenant), Some(yes.clone())).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = app.req("POST", &format!("{bill}/paid"), Some(&tenant), Some(json!({ "how": "cash" }))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = app.req("PUT", &page, Some(&tenant), Some(terms(json!({ "rent": 1 })))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Slip, turned down, sent again, confirmed
    let slip = format!("{bill}/slip");
    let (st, _) = send_form(&app, &stranger, &slip, &[], &[("s.png", &picture(1))]).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = send_form(&app, &owner, &slip, &[], &[("s.png", &picture(1))]).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, v) = send_form(&app, &tenant, &slip, &[], &[("s.png", &picture(1))]).await;
    assert_eq!((st, &v["data"]["status"]), (StatusCode::OK, &json!("checking")), "{v}");
    let (st, headers, bytes) = download(&app, &owner, &slip).await;
    assert_eq!((st, headers["content-type"].to_str().unwrap()), (StatusCode::OK, "image/jpeg"));
    assert!(bytes.starts_with(&[0xFF, 0xD8]) && headers["cache-control"].to_str().unwrap().contains("no-store"));
    let (st, _) = app.req("DELETE", &bill, Some(&owner), None).await;
    assert_eq!(st, StatusCode::CONFLICT, "the money may be on its way");
    let (st, _) = app.req("POST", &format!("{bill}/decide"), Some(&owner), Some(json!({ "approve": false }))).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "the tenant needs a reason");
    app.outbox.clear();
    let no = json!({ "approve": false, "note": "ยอดไม่ครบ" });
    let (st, _) = app.req("POST", &format!("{bill}/decide"), Some(&owner), Some(no)).await;
    assert_eq!(st, StatusCode::OK);
    assert!(app.outbox.to(&tenant.email, 1).await[0].text.contains("ยอดไม่ครบ"));
    send_form(&app, &tenant, &slip, &[], &[("s.png", &picture(2))]).await;
    let (st, v) = app.req("POST", &format!("{bill}/decide"), Some(&owner), Some(yes.clone())).await;
    assert_eq!((st, &v["data"]["paid_how"]), (StatusCode::OK, &json!("slip")), "{v}");
    let (st, _) = app.req("POST", &format!("{bill}/decide"), Some(&owner), Some(yes)).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (_, v) = app.req("GET", &bill, Some(&tenant), None).await;
    assert!(v["data"]["qr_payload"].is_null() && v["data"]["bill"]["paid_at"].is_string(), "{v}");

    // The same slip does not pay the next month, cash does
    run(&app.pool, &app.mailer, day + Months::new(1)).await.unwrap();
    let next = bills(&app, &tenant, &rental).await[0]["id"].as_str().unwrap().to_string();
    let (st, _) = send_form(&app, &tenant, &format!("/rental-bills/{next}/slip"), &[], &[("s.png", &picture(2))]).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, v) = app.req("POST", &format!("/rental-bills/{next}/paid"), Some(&owner), Some(json!({ "how": "cash" }))).await;
    assert_eq!((st, &v["data"]["status"]), (StatusCode::OK, &json!("paid")), "{v}");
}

#[tokio::test]
#[serial]
async fn meters_make_a_draft_that_the_owner_completes() {
    let app = start(|_| {}).await;
    let owner = app.account("owner", "user").await;
    let tenant = app.account("tenant", "user").await;
    let metered = json!({ "water_rate": 1800, "power_rate": 750, "water_start": 100, "power_start": 2000 });
    let rental = rent_out(&app, &owner, metered).await;
    move_in(&app, &owner, &tenant, &rental).await;
    let day = next_bill_day(&app, &owner, &rental).await;
    app.outbox.clear();
    run(&app.pool, &app.mailer, day).await.unwrap();
    assert!(app.outbox.to(&owner.email, 1).await[0].subject.contains("รอเลขมิเตอร์"));
    app.outbox.to(&tenant.email, 0).await;
    let draft = bills(&app, &owner, &rental).await[0].clone();
    assert_eq!(draft["status"], "draft");
    let bill = format!("/rental-bills/{}", draft["id"].as_str().unwrap());
    assert!(bills(&app, &tenant, &rental).await.is_empty(), "not finished yet");
    let (st, _) = app.req("GET", &bill, Some(&tenant), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (_, v) = app.req("GET", "/rentals", Some(&tenant), None).await;
    assert!(v["data"]["items"][0]["open_bill"].is_null(), "{v}");
    let (_, v) = app.req("GET", &bill, Some(&owner), None).await;
    assert_eq!((&v["data"]["bill"]["water_from"], &v["data"]["bill"]["power_from"]), (&json!(100), &json!(2000)), "{v}");

    let save = |change: Value| {
        let mut body = json!({ "rent": 8500, "water_to": 112, "power_to": 2131, "issue": true });
        for (key, value) in change.as_object().unwrap() {
            body[key] = value.clone();
        }
        body
    };
    for wrong in [json!({ "water_to": null }), json!({ "power_to": 1999 }), json!({ "rent": 0, "water_to": 100, "power_to": 2000 })] {
        let (st, v) = app.req("PUT", &bill, Some(&owner), Some(save(wrong))).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    }
    let extras = json!([{ "label": "ค่าส่วนกลาง", "amount": 300 }, { "label": "ส่วนลดปีใหม่", "amount": -500 }]);
    let (st, v) = app.req("PUT", &bill, Some(&owner), Some(save(json!({ "extras": extras })))).await;
    // 8,500 + 12 x 18 + 131 x 7.50 (982.50) + 300 - 500
    assert_eq!((st, &v["data"]["total"]), (StatusCode::OK, &json!(8500 + 216 + 983 - 200)), "{v}");
    assert_eq!(v["data"]["status"], "waiting");
    assert!(app.outbox.to(&tenant.email, 1).await[0].text.contains("9,499"));

    // A correction says so. New rates in the contract do not change a bill that went out
    let new_rate = json!({ "water_rate": 2500, "power_rate": 750, "water_start": 100, "power_start": 2000 });
    let (st, _) = app.req("PUT", &format!("/rentals/{rental}"), Some(&owner), Some(terms(new_rate))).await;
    assert_eq!(st, StatusCode::OK);
    app.outbox.clear();
    let (_, v) = app.req("PUT", &bill, Some(&owner), Some(save(json!({ "water_to": 113 })))).await;
    assert_eq!((&v["data"]["water_amount"], &v["data"]["total"]), (&json!(234), &json!(8500 + 234 + 983)), "{v}");
    assert!(app.outbox.to(&tenant.email, 1).await[0].subject.contains("มีการแก้ไข"));

    // The next month starts where this one ended, and then this one is fixed
    run(&app.pool, &app.mailer, day + Months::new(1)).await.unwrap();
    let next = format!("/rental-bills/{}", bills(&app, &owner, &rental).await[0]["id"].as_str().unwrap());
    let (_, v) = app.req("GET", &next, Some(&owner), None).await;
    assert_eq!((&v["data"]["bill"]["water_from"], &v["data"]["bill"]["power_from"]), (&json!(113), &json!(2131)));
    let (_, v) = app.req("PUT", &next, Some(&owner), Some(save(json!({ "water_to": 120, "power_to": 2200 })))).await;
    assert_eq!(v["data"]["water_amount"], 175, "7 x 25: {v}");
    let (st, _) = app.req("PUT", &bill, Some(&owner), Some(save(json!({ "water_to": 118 })))).await;
    assert_eq!(st, StatusCode::CONFLICT, "five units would be charged twice");
}

#[tokio::test]
#[serial]
async fn the_clock_reminds_and_stops_when_the_rental_ends() {
    let app = start(|_| {}).await;
    let owner = app.account("owner", "user").await;
    let tenant = app.account("tenant", "user").await;
    let rental = rent_out(&app, &owner, json!({})).await;
    move_in(&app, &owner, &tenant, &rental).await;
    let day = next_bill_day(&app, &owner, &rental).await;
    let at = |days: i64| run(&app.pool, &app.mailer, day + Duration::days(days));
    at(0).await.unwrap();
    app.outbox.to(&tenant.email, 1).await;
    app.outbox.clear();

    at(3).await.unwrap();
    app.outbox.wait_for(0).await;
    at(4).await.unwrap();
    at(5).await.unwrap();
    assert!(app.outbox.wait_for(1).await[0].subject.contains("ใกล้ครบกำหนด"), "once, the day before");
    app.outbox.clear();
    at(6).await.unwrap();
    at(9).await.unwrap();
    assert!(app.outbox.to(&owner.email, 1).await[0].subject.contains("เลยกำหนด"));
    app.outbox.to(&tenant.email, 1).await;

    // A bill the owner cancelled does not come back. One by hand can take its place
    let first = bills(&app, &owner, &rental).await[0].clone();
    let (st, _) = app.req("DELETE", &format!("/rental-bills/{}", first["id"].as_str().unwrap()), Some(&owner), None).await;
    assert_eq!(st, StatusCode::OK);
    at(10).await.unwrap();
    let open = |list: Vec<Value>| list.into_iter().filter(|b| b["status"] != "cancelled").count();
    assert_eq!(open(bills(&app, &owner, &rental).await), 0);
    let by_hand = json!({ "month": first["month"], "rent": 4000, "issue": true });
    let uri = format!("/rentals/{rental}/bills");
    let (st, v) = app.req("POST", &uri, Some(&owner), Some(by_hand.clone())).await;
    assert_eq!((st, &v["data"]["total"]), (StatusCode::CREATED, &json!(4000)), "{v}");
    let (st, _) = app.req("POST", &uri, Some(&owner), Some(by_hand)).await;
    assert_eq!(st, StatusCode::CONFLICT);

    // A contract without much time left is brought up once, and again when its end moves
    let end = today() + Duration::days(20);
    let (st, v) = app.req("PUT", &format!("/rentals/{rental}"), Some(&owner), Some(terms(json!({ "ends_on": end.to_string() })))).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    sqlx::query("UPDATE rentals SET next_bill_on = '2099-01-05'").execute(&app.pool).await.unwrap();
    sqlx::query("UPDATE rental_bills SET reminded = 2").execute(&app.pool).await.unwrap();
    app.outbox.clear();
    run(&app.pool, &app.mailer, today()).await.unwrap();
    run(&app.pool, &app.mailer, today()).await.unwrap();
    assert!(app.outbox.wait_for(2).await[0].subject.contains("สัญญาเช่าใกล้หมด"));

    let ended = json!({ "ended_on": today().to_string(), "deposit_returned": 15000, "note": "หักค่าทาสี" });
    let (st, _) = app.req("POST", &format!("/rentals/{rental}/end"), Some(&tenant), Some(ended.clone())).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let too_much = json!({ "ended_on": today().to_string(), "deposit_returned": 99999 });
    let (st, _) = app.req("POST", &format!("/rentals/{rental}/end"), Some(&owner), Some(too_much)).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    let (st, v) = app.req("POST", &format!("/rentals/{rental}/end"), Some(&owner), Some(ended.clone())).await;
    assert_eq!((st, &v["data"]["deposit_returned"]), (StatusCode::OK, &json!(15000)), "{v}");
    let (st, _) = app.req("POST", &format!("/rentals/{rental}/end"), Some(&owner), Some(ended)).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let before = bills(&app, &tenant, &rental).await.len();
    run(&app.pool, &app.mailer, NaiveDate::from_ymd_opt(2099, 6, 1).unwrap()).await.unwrap();
    assert_eq!(bills(&app, &tenant, &rental).await.len(), before, "no bills after the end");
    let (st, _) = app.req("DELETE", &format!("/rentals/{rental}"), Some(&owner), None).await;
    assert_eq!(st, StatusCode::CONFLICT, "a tenant has part in it");
}

#[tokio::test]
#[serial]
async fn terms_are_checked_and_mistakes_can_go() {
    let app = start(|_| {}).await;
    let owner = app.account("owner", "user").await;
    let other = app.account("other", "agent").await;
    let not_mine = app.listing(&other, "คอนโดคนอื่น", 2_000_000).await;
    for (wrong, want) in [
        (json!({ "promptpay_id": "1234" }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "bill_day": 31 }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "rent": 0 }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "room": "  " }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "ends_on": "2026-01-05" }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "starts_on": "2569-01-05" }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "property_id": not_mine["id"] }), StatusCode::FORBIDDEN),
    ] {
        let (st, v) = app.req("POST", "/rentals", Some(&owner), Some(terms(wrong.clone()))).await;
        assert_eq!(st, want, "{wrong}: {v}");
    }
    let mine = app.listing(&owner, "คอนโดของฉัน", 12_000).await;
    let rental = rent_out(&app, &owner, json!({ "property_id": mine["id"] })).await;
    let (_, v) = app.req("GET", &format!("/rentals/{rental}"), Some(&owner), None).await;
    assert_eq!(v["data"]["rental"]["property_slug"], mine["slug"], "{v}");

    // Another bill day: the next one from today, and no second bill for a month that has one
    let month = today().with_day(1).unwrap();
    let by_hand = json!({ "month": month.to_string(), "rent": 5000, "issue": true });
    app.req("POST", &format!("/rentals/{rental}/bills"), Some(&owner), Some(by_hand)).await;
    let day_28 = terms(json!({ "bill_day": 28, "property_id": mine["id"] }));
    let (st, _) = app.req("PUT", &format!("/rentals/{rental}"), Some(&owner), Some(day_28)).await;
    assert_eq!(st, StatusCode::OK);
    let next = next_bill_day(&app, &owner, &rental).await;
    assert!(next >= month + Months::new(1) && next.day() == 28, "{next}");

    let (st, _) = app.req("DELETE", &format!("/rentals/{rental}"), Some(&owner), None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (_, v) = app.req("GET", "/rentals", Some(&owner), None).await;
    assert_eq!(v["data"]["items"], json!([]));
}

#[tokio::test]
#[serial]
async fn contracts_and_repairs_stay_between_the_two() {
    let app = start(|_| {}).await;
    let owner = app.account("owner", "user").await;
    let tenant = app.account("tenant", "user").await;
    let stranger = app.account("stranger", "admin").await;
    let rental = rent_out(&app, &owner, json!({})).await;
    move_in(&app, &owner, &tenant, &rental).await;
    let files = format!("/rentals/{rental}/files");

    let pdf = b"%PDF-1.7 a contract".to_vec();
    let (st, v) = send_form(&app, &owner, &files, &[], &[("สัญญา\"เช่า.pdf", &pdf)]).await;
    assert_eq!((st, &v["data"]["mime"]), (StatusCode::CREATED, &json!("application/pdf")), "{v}");
    let contract = format!("{files}/{}", v["data"]["id"].as_str().unwrap());
    let (st, headers, bytes) = download(&app, &tenant, &contract).await;
    assert_eq!((st, bytes), (StatusCode::OK, pdf.clone()));
    let how = headers["content-disposition"].to_str().unwrap();
    assert!(how.starts_with("attachment") && !how.contains('"'), "a PDF is saved, not shown in the page: {how}");
    let (st, _, _) = download(&app, &stranger, &contract).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = send_form(&app, &tenant, &files, &[], &[("x.pdf", &pdf)]).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    for bad in [b"<html><script>alert(1)</script>".to_vec(), b"MZ program".to_vec()] {
        let (st, _) = send_form(&app, &owner, &files, &[], &[("a.pdf", &bad)]).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    for n in 0..9 {
        let (st, _) = send_form(&app, &owner, &files, &[], &[("p.png", &picture(n))]).await;
        assert_eq!(st, StatusCode::CREATED);
    }
    let (st, _) = send_form(&app, &owner, &files, &[], &[("p.png", &picture(99))]).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "ten at most");

    // The tenant reports, the owner plans and closes
    let repairs = format!("/rentals/{rental}/repairs");
    app.outbox.clear();
    let photo = picture(7);
    let (st, v) = send_form(&app, &tenant, &repairs, &[("title", "ก๊อกน้ำรั่ว"), ("detail", "ใต้อ่างล้างจาน")], &[("a.png", &photo)]).await;
    assert_eq!((st, &v["data"]["by_owner"]), (StatusCode::CREATED, &json!(false)), "{v}");
    assert!(app.outbox.to(&owner.email, 1).await[0].text.contains("ก๊อกน้ำรั่ว"));
    let repair = format!("/rental-repairs/{}", v["data"]["id"].as_str().unwrap());
    let picture_url = format!("{repair}/photos/{}", v["data"]["photos"][0].as_str().unwrap());
    let (st, _, bytes) = download(&app, &owner, &picture_url).await;
    assert!(st == StatusCode::OK && bytes.starts_with(&[0xFF, 0xD8]));
    let (st, _, _) = download(&app, &stranger, &picture_url).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = send_form(&app, &stranger, &repairs, &[("title", "x")], &[]).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let four: Vec<(&str, &[u8])> = vec![("a.png", photo.as_slice()); 4];
    let (st, _) = send_form(&app, &tenant, &repairs, &[("title", "x")], &four).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = app.req("PATCH", &repair, Some(&stranger), Some(json!({ "status": "cancelled" }))).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = app.req("PATCH", &repair, Some(&tenant), Some(json!({ "status": "done" }))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    app.outbox.clear();
    let plan = json!({ "status": "planned", "visit_on": "2027-02-05", "answer": "ช่างไปบ่ายสอง" });
    let (st, v) = app.req("PATCH", &repair, Some(&owner), Some(plan)).await;
    assert_eq!((st, &v["data"]["visit_on"]), (StatusCode::OK, &json!("2027-02-05")), "{v}");
    let mail = &app.outbox.to(&tenant.email, 1).await[0];
    assert!(mail.text.contains("5 ก.พ. 2570") && mail.text.contains("ช่างไปบ่ายสอง"), "{mail:?}");
    let (_, v) = app.req("GET", "/rentals", Some(&owner), None).await;
    assert_eq!(v["data"]["items"][0]["open_repairs"], 1);
    app.req("PATCH", &repair, Some(&owner), Some(json!({ "status": "done" }))).await;
    let (st, _) = app.req("PATCH", &repair, Some(&tenant), Some(json!({ "status": "cancelled" }))).await;
    assert_eq!(st, StatusCode::CONFLICT);

    // The link reached the wrong person: they see nothing any more
    let (st, _) = app.req("DELETE", &format!("/rentals/{rental}/tenant"), Some(&owner), None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _, _) = download(&app, &tenant, &contract).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[serial]
async fn leaving_keeps_the_other_sides_records() {
    let app = start(|_| {}).await;
    let owner = app.account("owner", "user").await;
    let tenant = app.account("tenant", "user").await;
    let password = || Some(json!({ "password": "Password123!" }));
    let paid_and_open = async |rental: &str| {
        let day = next_bill_day(&app, &owner, rental).await;
        for month in 0..2 {
            run(&app.pool, &app.mailer, day + Months::new(month)).await.unwrap();
            let id = bills(&app, &tenant, rental).await[0]["id"].as_str().unwrap().to_string();
            send_form(&app, &tenant, &format!("/rental-bills/{id}/slip"), &[], &[("s.png", &picture(rand::random()))]).await;
            if month == 0 {
                app.req("POST", &format!("/rental-bills/{id}/decide"), Some(&owner), Some(json!({ "approve": true }))).await;
            }
        }
    };
    let rental = rent_out(&app, &owner, json!({})).await;
    move_in(&app, &owner, &tenant, &rental).await;
    paid_and_open(&rental).await;
    send_form(&app, &tenant, &format!("/rentals/{rental}/repairs"), &[("title", "แอร์ไม่เย็น")], &[("a.png", &picture(3))]).await;
    send_form(&app, &owner, &format!("/rentals/{rental}/files"), &[], &[("c.pdf", b"%PDF-1.7")]).await;

    // The tenant leaves: their pictures go, the owner's book stays right
    let (st, v) = app.req("POST", "/auth/delete-account", Some(&tenant), password()).await;
    assert_eq!(st, StatusCode::NO_CONTENT, "{v}");
    let (_, v) = app.req("GET", &format!("/rentals/{rental}"), Some(&owner), None).await;
    let list = v["data"]["bills"].as_array().unwrap();
    assert_eq!((&list[0]["status"], &list[1]["status"]), (&json!("waiting"), &json!("paid")), "{v}");
    assert!(list.iter().all(|b| b["has_slip"] == false) && v["data"]["repairs"][0]["photos"] == json!([]));
    assert_eq!((&v["data"]["rental"]["tenant_joined"], v["data"]["files"].as_array().unwrap().len()), (&json!(false), 1));

    // The owner leaves: another tenant still finds the bill they paid
    let tenant = app.account("second", "user").await;
    let second = rent_out(&app, &owner, json!({ "room": "ห้อง 305" })).await;
    move_in(&app, &owner, &tenant, &second).await;
    let day = next_bill_day(&app, &owner, &second).await;
    run(&app.pool, &app.mailer, day).await.unwrap();
    let id = bills(&app, &tenant, &second).await[0]["id"].as_str().unwrap().to_string();
    app.req("POST", &format!("/rental-bills/{id}/paid"), Some(&owner), Some(json!({ "how": "cash" }))).await;
    run(&app.pool, &app.mailer, day + Months::new(1)).await.unwrap();
    let (st, _) = app.req("POST", "/auth/delete-account", Some(&owner), password()).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, v) = app.req("GET", &format!("/rentals/{second}"), Some(&tenant), None).await;
    assert_eq!((st, &v["data"]["rental"]["owner_name"]), (StatusCode::OK, &json!("บัญชีที่ลบแล้ว")), "{v}");
    let list = v["data"]["bills"].as_array().unwrap();
    assert_eq!((&list[0]["status"], &list[1]["status"]), (&json!("cancelled"), &json!("paid")), "{v}");
    assert!(!v.to_string().contains("081-234-5678"), "{v}");
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM rentals").fetch_one(&app.pool).await.unwrap();
    assert_eq!(left, 1, "the one without a tenant is gone");
}
