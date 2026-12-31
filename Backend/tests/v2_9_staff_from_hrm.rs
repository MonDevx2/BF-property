//! Staff who sign in with BF-HRM, against a small BF-HRM made here.

mod common;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use bf_property_api::services::hrm_client::HrmClient;
use bf_property_api::services::staff_service;
use common::{start, Account, App};
use serde_json::{json, Value};
use serial_test::serial;
use std::sync::{Arc, Mutex};

const KEY: &str = "a-shared-key-between-both-systems-1234";

/// The people with access. A ticket is the person's employee_id.
#[derive(Clone, Default)]
struct Hrm(Arc<Mutex<Vec<Value>>>);

impl Hrm {
    fn set(&self, people: Vec<Value>) {
        *self.0.lock().unwrap() = people;
    }

    async fn open(&self) -> String {
        fn known(h: &HeaderMap) -> bool {
            h.get("x-service-key").is_some_and(|k| k == KEY)
        }
        let router = Router::new()
            .route(
                "/api/v1/apps/bfproperty/redeem",
                post(|State(hrm): State<Hrm>, h: HeaderMap, Json(body): Json<Value>| async move {
                    let people = hrm.0.lock().unwrap();
                    match people.iter().find(|p| known(&h) && p["employee_id"] == body["ticket"]) {
                        Some(p) => (StatusCode::OK, Json(json!({ "data": p }))),
                        None => (StatusCode::UNAUTHORIZED, Json(json!({}))),
                    }
                }),
            )
            .route(
                "/api/v1/apps/bfproperty/people",
                get(|State(hrm): State<Hrm>| async move { Json(json!({ "data": *hrm.0.lock().unwrap() })) }),
            )
            .with_state(self.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        url
    }
}

fn person(n: u8, email: &str, role: &str, version: i32) -> Value {
    json!({
        "employee_id": format!("00000000-0000-0000-0000-0000000000{n:02}"), "code": format!("BF{n:03}"),
        "email": email, "full_name": format!("พนักงาน {n}"), "phone": null, "role": role, "session_version": version
    })
}

async fn sign_in(app: &App, person: &Value) -> (StatusCode, Value) {
    app.req("POST", "/auth/hrm", None, Some(json!({ "ticket": person["employee_id"] }))).await
}

fn account(v: &Value) -> Account {
    Account {
        token: v["data"]["access_token"].as_str().unwrap().into(),
        id: v["data"]["user"]["id"].as_str().unwrap().parse().unwrap(),
        email: v["data"]["user"]["email"].as_str().unwrap().into(),
    }
}

#[tokio::test]
#[serial]
async fn hrm_decides_who_works_in_the_back_office() {
    let hrm = Hrm::default();
    let url = hrm.open().await;
    let app = start(|c| {
        c.hrm_api_url = Some(url);
        c.hrm_service_key = Some(KEY.into());
    })
    .await;
    let client = HrmClient::from_config(&app.config);
    let (mint, own) = (person(1, "Mint@bf.test", "MODERATOR", 1), person(2, "boss@v29.test", "ADMIN", 1));
    hrm.set(vec![mint.clone(), own.clone()]);

    let (st, _) = app.req("POST", "/auth/hrm", None, Some(json!({ "ticket": "made-up" }))).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, v) = sign_in(&app, &mint).await;
    assert_eq!((st, &v["data"]["user"]["role"]), (StatusCode::OK, &json!("moderator")), "{v}");
    let staff = account(&v);
    assert_eq!(staff.email, "mint@bf.test");
    let (st, _) = app.req("GET", "/admin/overview", Some(&staff), None).await;
    assert_eq!(st, StatusCode::OK);

    // No second way in: no password here, no reset mail, no role change
    app.outbox.clear();
    app.req("POST", "/auth/forgot-password", None, Some(json!({ "email": staff.email }))).await;
    let resets: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM password_reset_tokens").fetch_one(&app.pool).await.unwrap();
    assert_eq!(resets, 0);
    let admin = app.account("admin", "admin").await;
    let role = json!({ "role": "admin" });
    let (st, _) = app.req("PATCH", &format!("/admin/users/{}/role", staff.id), Some(&admin), Some(role)).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, _) = app.req("POST", "/auth/delete-account", Some(&staff), Some(json!({ "password": "x" }))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // A new password in BF-HRM ends the session here, and losing access ends the work
    staff_service::sync(&app.pool, &client).await.unwrap();
    let (st, _) = app.req("GET", "/users/me", Some(&staff), None).await;
    assert_eq!(st, StatusCode::OK, "nothing changed");
    hrm.set(vec![person(1, "mint@bf.test", "MODERATOR", 2)]);
    staff_service::sync(&app.pool, &client).await.unwrap();
    let (st, _) = app.req("GET", "/users/me", Some(&staff), None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let staff = account(&sign_in(&app, &mint).await.1);
    hrm.set(vec![]);
    staff_service::sync(&app.pool, &client).await.unwrap();
    let (st, _) = app.req("GET", "/admin/overview", Some(&staff), None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, _) = sign_in(&app, &mint).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
#[serial]
async fn an_account_from_before_is_linked_by_an_admin() {
    let hrm = Hrm::default();
    let url = hrm.open().await;
    let app = start(|c| {
        c.hrm_api_url = Some(url);
        c.hrm_service_key = Some(KEY.into());
    })
    .await;
    let admin = app.account("admin", "admin").await;
    let old = app.account("old", "moderator").await;
    let (them, boss) = (person(3, &old.email, "ADMIN", 4), person(4, &admin.email, "ADMIN", 1));
    hrm.set(vec![them.clone(), boss]);

    let (st, _) = sign_in(&app, &them).await;
    assert_eq!(st, StatusCode::CONFLICT, "anyone could have registered that address");
    let (st, _) = app.req("POST", &format!("/admin/users/{}/link-hrm", admin.id), Some(&admin), None).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "one admin stays for when BF-HRM is down");
    let stranger = app.account("stranger", "user").await;
    let (st, _) = app.req("POST", &format!("/admin/users/{}/link-hrm", stranger.id), Some(&admin), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, v) = app.req("POST", &format!("/admin/users/{}/link-hrm", old.id), Some(&admin), None).await;
    assert_eq!(st, StatusCode::NO_CONTENT, "{v}");

    let login = json!({ "email": old.email, "password": "Password123!" });
    let (st, _) = app.req("POST", "/auth/login", None, Some(login)).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, v) = sign_in(&app, &them).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!((account(&v).id, &v["data"]["user"]["role"]), (old.id, &json!("admin")));
    let (_, v) = app.req("GET", "/admin/users?search=old", Some(&admin), None).await;
    assert_eq!(v["data"][0]["is_hrm"], true, "{v}");
}

#[tokio::test]
#[serial]
async fn without_bf_hrm_nothing_is_there() {
    let app = start(|_| {}).await;
    let (st, _) = app.req("POST", "/auth/hrm", None, Some(json!({ "ticket": "x" }))).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
