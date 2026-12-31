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
    let upload_dir = std::env::temp_dir().join(format!("bf-v27-test-{}", Uuid::new_v4()));
    tokio::fs::create_dir_all(&upload_dir).await.unwrap();

    let mut cfg = Config::for_test(db_url.clone(), upload_dir);
    cfg.listing_review = true;
    cfg.auth_rate_limit_per_minute = 300;
    cfg.write_rate_limit_per_minute = 300;
    cfg.rate_limit_per_minute = 500;

    let pool = create_pool(&db_url).await.expect("connect test db");
    run_migrations(&pool).await.expect("run migrations");
    sqlx::query(
        "TRUNCATE TABLE agency_members, agencies, role_applications, agent_leads, property_price_history, agent_reviews, property_shares, push_subscriptions, chat_reports, user_blocks, chat_messages, chat_rooms, security_audit_logs, property_reports, inquiry_replies, notifications, saved_searches, email_verification_tokens, contact_inquiries, favorites, properties, password_reset_tokens, refresh_tokens, subscriptions, users RESTART IDENTITY CASCADE",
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


async fn req(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(format!("/api/v1{uri}"));
    if let Some(t) = token {
        builder = builder.header("Authorization", format!("Bearer {t}"));
    }
    let payload = match body {
        Some(v) => {
            builder = builder.header("Content-Type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let resp = app.clone().oneshot(builder.body(payload).unwrap()).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

struct Account {
    token: String,
    id: String,
    email: String,
}

/// Registers an account with a verified email and gives it a role.
async fn account(app: &axum::Router, pool: &sqlx::PgPool, name: &str, role: &str) -> Account {
    let email = format!("{name}@v27.test");
    let (st, v) = req(
        app,
        "POST",
        "/auth/register",
        None,
        Some(json!({ "email": email, "password": "Password123!", "display_name": name })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let id = v["data"]["user"]["id"].as_str().unwrap().to_string();
    sqlx::query(
        "UPDATE users SET role = $1, email_verified_at = NOW(), is_verified_agent = $1 IN ('agent','agency_owner') WHERE id = $2::uuid",
    )
    .bind(role)
    .bind(&id)
    .execute(pool)
    .await
    .unwrap();
    if role == "agency_owner" {
        sqlx::query("INSERT INTO agencies (owner_id, name) VALUES ($1::uuid, 'Test Agency')")
            .bind(&id)
            .execute(pool)
            .await
            .unwrap();
    }
    Account { token: v["data"]["access_token"].as_str().unwrap().to_string(), id, email }
}

fn listing(name: &str, price: i64) -> Value {
    json!({
        "name": name, "property_type": 3, "listing_intent": "sale", "status": 1, "price": price,
        "property_size": 50.0, "bedrooms": 1, "bathrooms": 1, "province": "กรุงเทพมหานคร"
    })
}

async fn create(app: &axum::Router, who: &Account, body: Value) -> Value {
    let (st, v) = req(app, "POST", "/properties", Some(&who.token), Some(body)).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    v["data"].clone()
}

/// Reads the version in the queue, as a reviewer does.
async fn queued(app: &axum::Router, staff: &Account, id: &str) -> Option<Value> {
    let (st, v) =
        req(app, "GET", "/admin/properties?status=pending", Some(&staff.token), None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    v["data"].as_array().unwrap().iter().find(|p| p["id"] == id).cloned()
}

async fn review(app: &axum::Router, staff: &Account, id: &str, body: Value) -> StatusCode {
    req(app, "PATCH", &format!("/admin/properties/{id}/review"), Some(&staff.token), Some(body))
        .await
        .0
}

async fn approve(app: &axum::Router, staff: &Account, id: &str) {
    let item = queued(app, staff, id).await.expect("listing is in the queue");
    let st =
        review(app, staff, id, json!({ "approve": true, "submitted_at": item["submitted_at"] }))
            .await;
    assert_eq!(st, StatusCode::OK);
}

async fn is_listed(app: &axum::Router, id: &str) -> bool {
    let (_, v) = req(app, "GET", "/properties?limit=50", None, None).await;
    v["data"].as_array().unwrap().iter().any(|p| p["id"] == id)
}

async fn notification_kinds(app: &axum::Router, who: &Account) -> Vec<String> {
    let (_, v) = req(app, "GET", "/notifications", Some(&who.token), None).await;
    v["data"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["kind"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[serial]
async fn a_new_listing_stays_hidden_until_it_is_approved() {
    let (app, pool) = setup_app().await;
    let member = account(&app, &pool, "member", "user").await;
    let buyer = account(&app, &pool, "buyer", "user").await;
    let moderator = account(&app, &pool, "moderator", "moderator").await;

    let (st, _) = req(
        &app,
        "POST",
        "/saved-searches",
        Some(&buyer.token),
        Some(json!({ "name": "Bangkok", "filters": { "province": "กรุงเทพมหานคร" }, "notify_email": false })),
    )
    .await;
    assert!(st.is_success());

    let p = create(&app, &member, listing("Hidden Condo", 3_000_000)).await;
    let id = p["id"].as_str().unwrap();
    assert_eq!(p["review_status"], "pending");

    // Hidden everywhere from others, by id and by slug, and nobody can contact or save it
    assert!(!is_listed(&app, id).await);
    for path in [id, p["slug"].as_str().unwrap()] {
        for sub in ["", "/price-history", "/similar", "/market-stats"] {
            let (st, _) =
                req(&app, "GET", &format!("/properties/{path}{sub}"), Some(&buyer.token), None).await;
            assert_eq!(st, StatusCode::NOT_FOUND, "{path}{sub}");
        }
    }
    let inquiry = json!({ "name": "Buyer", "email": buyer.email, "phone": "0812345678" });
    for (uri, body) in [
        (format!("/properties/{id}/inquiries"), Some(inquiry)),
        ("/chat/rooms".to_string(), Some(json!({ "property_id": id }))),
        (format!("/favorites/{id}"), None),
        (format!("/properties/{id}/share"), Some(json!({ "channel": "line" }))),
        (format!("/properties/{id}/report"), Some(json!({ "reason": "scam" }))),
    ] {
        let (st, v) = req(&app, "POST", &uri, Some(&buyer.token), body).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{uri}: {v}");
    }
    let (_, agent) = req(&app, "GET", &format!("/agents/{}", member.id), None, None).await;
    assert_eq!(agent["data"]["properties"].as_array().unwrap().len(), 0);
    assert!(notification_kinds(&app, &buyer).await.is_empty());

    // The owner and the staff can open it; neither counts as a view
    for who in [&member, &moderator] {
        let (st, v) = req(&app, "GET", &format!("/properties/{id}"), Some(&who.token), None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["data"]["view_count"], 0);
    }

    // A member cannot approve, and an edit makes the version that was read stale
    let read = queued(&app, &moderator, id).await.unwrap();
    let yes = json!({ "approve": true, "submitted_at": read["submitted_at"] });
    assert_eq!(review(&app, &member, id, yes.clone()).await, StatusCode::FORBIDDEN);
    let (st, _) = req(
        &app,
        "PUT",
        &format!("/properties/{id}"),
        Some(&member.token),
        Some(listing("Swapped Condo", 3_000_000)),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(review(&app, &moderator, id, yes).await, StatusCode::CONFLICT);
    assert_eq!(
        review(&app, &moderator, id, json!({ "approve": true })).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert!(!is_listed(&app, id).await);

    approve(&app, &moderator, id).await;
    assert!(is_listed(&app, id).await);
    assert_eq!(notification_kinds(&app, &buyer).await, ["saved_search_match"]);
    assert_eq!(notification_kinds(&app, &member).await, ["listing_approved"]);

    // Turning it down needs a reason, which only the owner reads; editing sends it back
    assert_eq!(
        review(&app, &moderator, id, json!({ "approve": false, "note": " " })).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let no = json!({ "approve": false, "note": "รูปไม่ตรงกับห้อง" });
    assert_eq!(review(&app, &moderator, id, no).await, StatusCode::OK);
    assert!(!is_listed(&app, id).await);
    let (_, mine) = req(&app, "GET", "/properties/mine", Some(&member.token), None).await;
    assert_eq!(mine["data"][0]["review_note"], "รูปไม่ตรงกับห้อง");
    let (_, v) = req(
        &app,
        "PUT",
        &format!("/properties/{id}"),
        Some(&member.token),
        Some(listing("Swapped Condo", 3_000_000)),
    )
    .await;
    assert_eq!(v["data"]["review_status"], "pending");
    approve(&app, &moderator, id).await;
    // The saved search alert went out only once
    assert_eq!(notification_kinds(&app, &buyer).await, ["saved_search_match"]);
}

#[tokio::test]
#[serial]
async fn edits_go_back_to_review_for_members_but_not_for_agents() {
    let (app, pool) = setup_app().await;
    let admin = account(&app, &pool, "admin", "admin").await;
    let member = account(&app, &pool, "member", "user").await;
    let agent = account(&app, &pool, "agent", "agent").await;

    let status_after = |who: &Account, id: String, body: Value| {
        let (app, token) = (app.clone(), who.token.clone());
        async move {
            let (st, v) =
                req(&app, "PUT", &format!("/properties/{id}"), Some(&token), Some(body)).await;
            assert_eq!(st, StatusCode::OK, "{v}");
            v["data"]["review_status"].as_str().unwrap().to_string()
        }
    };

    let p = create(&app, &member, listing("Member Condo", 1_000_000)).await;
    let id = p["id"].as_str().unwrap().to_string();
    approve(&app, &admin, &id).await;
    // A small price change is fine, a large one or a new name is not
    assert_eq!(status_after(&member, id.clone(), listing("Member Condo", 900_000)).await, "approved");
    assert_eq!(status_after(&member, id.clone(), listing("Member Condo", 100_000)).await, "pending");
    approve(&app, &admin, &id).await;
    assert_eq!(status_after(&member, id.clone(), listing("Other Condo", 100_000)).await, "pending");

    let p = create(&app, &agent, listing("Agent Condo", 1_000_000)).await;
    let id = p["id"].as_str().unwrap().to_string();
    assert_eq!(p["review_status"], "pending");
    approve(&app, &admin, &id).await;
    assert_eq!(status_after(&agent, id.clone(), listing("Agent Loft", 500_000)).await, "approved");
    // A listing that staff took down needs a review, whoever owns it
    assert_eq!(
        review(&app, &admin, &id, json!({ "approve": false, "note": "no" })).await,
        StatusCode::OK
    );
    assert_eq!(status_after(&agent, id.clone(), listing("Agent Loft", 500_000)).await, "pending");

    // An admin's own listing is live at once. A private one is not in the queue.
    let p = create(&app, &admin, listing("Admin Condo", 1_000_000)).await;
    assert!(is_listed(&app, p["id"].as_str().unwrap()).await);
    let mut private = listing("Private Condo", 1_000_000);
    private["status"] = json!(4);
    let p = create(&app, &member, private).await;
    let id = p["id"].as_str().unwrap();
    assert!(queued(&app, &admin, id).await.is_none());
    let (_, v) = req(
        &app,
        "PATCH",
        &format!("/properties/{id}/status"),
        Some(&member.token),
        Some(json!({ "status": 1 })),
    )
    .await;
    assert_eq!(v["data"]["review_status"], "pending");
    assert!(queued(&app, &admin, id).await.is_some());
}

#[tokio::test]
#[serial]
async fn members_have_a_listing_limit_and_no_agent_tools() {
    let (app, pool) = setup_app().await;
    let admin = account(&app, &pool, "admin", "admin").await;
    let member = account(&app, &pool, "member", "user").await;
    let mut first = String::new();
    for n in 0..5 {
        let p = create(&app, &member, listing(&format!("Condo {n}"), 1_000_000)).await;
        first = p["id"].as_str().unwrap().to_string();
    }
    let sixth = listing("Condo 6", 1_000_000);
    let (st, _) = req(&app, "POST", "/properties", Some(&member.token), Some(sixth.clone())).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Selling one frees a place, and taking it back needs one
    let status_uri = format!("/properties/{first}/status");
    let (st, _) =
        req(&app, "PATCH", &status_uri, Some(&member.token), Some(json!({ "status": 3 }))).await;
    assert_eq!(st, StatusCode::OK);
    create(&app, &member, sixth).await;
    let (st, _) =
        req(&app, "PATCH", &status_uri, Some(&member.token), Some(json!({ "status": 1 }))).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = req(
        &app,
        "PUT",
        &format!("/properties/{first}"),
        Some(&member.token),
        Some(listing("Condo again", 1_000_000)),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let lead = json!({ "contact_name": "Khun A" });
    let (st, _) = req(&app, "POST", "/crm/leads", Some(&member.token), Some(lead.clone())).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let boost = format!("/properties/{first}/boost");
    let (st, _) =
        req(&app, "POST", &boost, Some(&member.token), Some(json!({ "is_featured": true }))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // The way up: apply, one request at a time, and an admin decides
    let form = json!({ "requested_role": "agent", "license_no": "TH-123" });
    let (st, v) = req(&app, "POST", "/role-applications", Some(&member.token), Some(form.clone())).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let (st, _) = req(&app, "POST", "/role-applications", Some(&member.token), Some(form)).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let decide = format!("/admin/role-applications/{}", v["data"]["id"].as_str().unwrap());
    let yes = Some(json!({ "approve": true }));
    let (st, _) = req(&app, "PATCH", &decide, Some(&member.token), yes.clone()).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = req(&app, "PATCH", &decide, Some(&admin.token), yes.clone()).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = req(&app, "PATCH", &decide, Some(&admin.token), yes).await;
    assert_eq!(st, StatusCode::CONFLICT);

    // The open session has the new role, and the checked licence number stays as it is
    let (_, me) = req(&app, "GET", "/users/me", Some(&member.token), None).await;
    assert_eq!(me["data"]["role"], "agent");
    assert_eq!(me["data"]["is_verified_agent"], true);
    let (_, me) = req(
        &app,
        "PUT",
        "/users/me",
        Some(&member.token),
        Some(json!({ "display_name": "Member", "license_no": "FAKE" })),
    )
    .await;
    assert_eq!(me["data"]["license_no"], "TH-123");
    let (st, _) = req(&app, "POST", "/crm/leads", Some(&member.token), Some(lead)).await;
    assert_eq!(st, StatusCode::CREATED);
}

#[tokio::test]
#[serial]
async fn moderators_review_and_suspend_but_change_no_roles_or_settings() {
    let (app, pool) = setup_app().await;
    let admin = account(&app, &pool, "admin", "admin").await;
    let moderator = account(&app, &pool, "moderator", "moderator").await;
    let seller = account(&app, &pool, "seller", "agent").await;
    let tok = Some(moderator.token.as_str());

    for uri in ["/admin/overview", "/admin/users", "/admin/properties", "/admin/reports", "/admin/chat-reports"] {
        assert_eq!(req(&app, "GET", uri, tok, None).await.0, StatusCode::OK, "{uri}");
        assert_eq!(
            req(&app, "GET", uri, Some(&seller.token), None).await.0,
            StatusCode::FORBIDDEN,
            "{uri}"
        );
    }
    let p = create(&app, &seller, listing("Seller Condo", 1_000_000)).await;
    let id = p["id"].as_str().unwrap();
    approve(&app, &moderator, id).await;
    for (method, uri, body) in [
        ("GET", "/admin/audit-logs".to_string(), None),
        ("GET", "/admin/role-applications".to_string(), None),
        ("GET", "/admin/bank-rates".to_string(), None),
        ("PATCH", format!("/admin/users/{}/role", moderator.id), Some(json!({ "role": "admin" }))),
        ("PATCH", format!("/admin/users/{}/verify-agent", seller.id), Some(json!({ "is_verified_agent": false }))),
        ("PATCH", format!("/admin/properties/{id}/feature"), Some(json!({ "is_featured": true }))),
        ("DELETE", format!("/admin/properties/{id}"), None),
        ("PUT", "/admin/system/settings".to_string(), Some(json!({ "maintenance": true, "announcement_active": false }))),
    ] {
        let (st, _) = req(&app, method, &uri, tok, body).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "{method} {uri}");
    }

    // Not a judge of their own listing
    let own = create(&app, &moderator, listing("Moderator Condo", 1_000_000)).await;
    let own_id = own["id"].as_str().unwrap();
    let item = queued(&app, &moderator, own_id).await.unwrap();
    let yes = json!({ "approve": true, "submitted_at": item["submitted_at"] });
    assert_eq!(review(&app, &moderator, own_id, yes).await, StatusCode::FORBIDDEN);

    // Suspension: 30 days at most, never staff, and it ends the session and hides the listings
    let uri = format!("/admin/users/{}/suspend", seller.id);
    let days = |n: i64| Some(json!({ "days": n, "reason": "ประกาศหลอกลวง" }));
    assert_eq!(req(&app, "PATCH", &uri, tok, days(31)).await.0, StatusCode::FORBIDDEN);
    let on_admin = format!("/admin/users/{}/suspend", admin.id);
    assert_eq!(req(&app, "PATCH", &on_admin, tok, days(1)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(req(&app, "PATCH", &uri, tok, days(7)).await.0, StatusCode::OK);
    assert!(!is_listed(&app, id).await);
    assert_eq!(
        req(&app, "GET", "/users/me", Some(&seller.token), None).await.0,
        StatusCode::UNAUTHORIZED
    );
    let login = Some(json!({ "email": seller.email, "password": "Password123!" }));
    assert_eq!(req(&app, "POST", "/auth/login", None, login.clone()).await.0, StatusCode::FORBIDDEN);
    let item = queued(&app, &moderator, id).await.unwrap();
    let yes = json!({ "approve": true, "submitted_at": item["submitted_at"] });
    assert_eq!(review(&app, &moderator, id, yes).await, StatusCode::CONFLICT);
    assert_eq!(req(&app, "PATCH", &uri, tok, Some(json!({ "days": 0 }))).await.0, StatusCode::OK);
    assert_eq!(req(&app, "POST", "/auth/login", None, login).await.0, StatusCode::OK);

    // A moderator cannot shorten what an admin set
    assert_eq!(req(&app, "PATCH", &uri, Some(&admin.token), days(365)).await.0, StatusCode::OK);
    assert_eq!(
        req(&app, "PATCH", &uri, tok, Some(json!({ "days": 0 }))).await.0,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
#[serial]
async fn an_agency_owner_runs_only_their_own_team() {
    let (app, pool) = setup_app().await;
    let owner = account(&app, &pool, "owner", "agency_owner").await;
    let rival = account(&app, &pool, "rival", "agency_owner").await;
    let ann = account(&app, &pool, "ann", "agent").await;
    let bob = account(&app, &pool, "bob", "agent").await;
    let member = account(&app, &pool, "member", "user").await;
    let own = Some(owner.token.as_str());

    let mut leads = Vec::new();
    for who in [&ann, &bob] {
        let (st, v) = req(
            &app,
            "POST",
            "/crm/leads",
            Some(&who.token),
            Some(json!({ "contact_name": "ลูกค้า" })),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        leads.push(v["data"]["id"].as_str().unwrap().to_string());
    }

    let invite = |email: &str| Some(json!({ "email": email }));
    assert_eq!(
        req(&app, "POST", "/agency/members", own, invite(&member.email)).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        req(&app, "POST", "/agency/members", Some(&ann.token), invite(&bob.email)).await.0,
        StatusCode::FORBIDDEN
    );
    for who in [&ann, &bob] {
        let (st, _) = req(&app, "POST", "/agency/members", own, invite(&who.email)).await;
        assert_eq!(st, StatusCode::OK);
    }

    // Nothing of an agent is visible before they accept
    let (_, v) = req(&app, "GET", "/agency/leads", own, None).await;
    assert_eq!(v["data"].as_array().unwrap().len(), 0);
    let (_, v) = req(&app, "GET", "/agency", own, None).await;
    assert_eq!(v["data"]["members"][1]["open_leads"], 0);

    let agency_id = v["data"]["id"].as_str().unwrap().to_string();
    let answer = format!("/agency/invitations/{agency_id}");
    for who in [&ann, &bob] {
        let (st, _) =
            req(&app, "POST", &answer, Some(&who.token), Some(json!({ "accept": true }))).await;
        assert_eq!(st, StatusCode::OK);
    }
    let (_, v) = req(&app, "GET", "/agency", own, None).await;
    assert_eq!(v["data"]["members"].as_array().unwrap().len(), 3);
    assert_eq!(v["data"]["members"][1]["open_leads"], 1);
    // An agent in the team sees the agency, not the others' numbers
    let (_, v) = req(&app, "GET", "/agency", Some(&ann.token), None).await;
    assert_eq!(v["data"]["name"], "Test Agency");
    assert_eq!(v["data"]["members"].as_array().unwrap().len(), 0);

    // Moving a customer: inside the team only, and only by its owner
    let transfer = format!("/agency/leads/{}/transfer", leads[0]);
    let to = |who: &Account| Some(json!({ "to_user_id": who.id }));
    for (token, target, expected) in [
        (&rival.token, &rival, StatusCode::NOT_FOUND),
        (&ann.token, &bob, StatusCode::FORBIDDEN),
        (&owner.token, &rival, StatusCode::NOT_FOUND),
        (&owner.token, &bob, StatusCode::OK),
    ] {
        let (st, v) = req(&app, "POST", &transfer, Some(token), to(target)).await;
        assert_eq!(st, expected, "{v}");
    }
    let (_, v) = req(&app, "GET", "/crm/leads", Some(&bob.token), None).await;
    assert_eq!(v["data"].as_array().unwrap().len(), 2);
    let (_, v) = req(&app, "GET", "/crm/leads", Some(&ann.token), None).await;
    assert_eq!(v["data"].as_array().unwrap().len(), 0);

    // Bob leaves with his customers, and the owner sees them no more
    let leave = format!("/agency/members/{}", bob.id);
    assert_eq!(
        req(&app, "DELETE", &leave, Some(&rival.token), None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(req(&app, "DELETE", &leave, Some(&bob.token), None).await.0, StatusCode::OK);
    let (_, v) = req(&app, "GET", "/agency/leads", own, None).await;
    assert_eq!(v["data"].as_array().unwrap().len(), 0);
}
