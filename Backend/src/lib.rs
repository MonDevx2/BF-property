pub mod config;
pub mod db;
pub mod dto;
pub mod error;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod openapi;
pub mod services;
pub mod utils;

use crate::config::Config;
use crate::middleware::rate_limit::{rate_limit_middleware, RateLimiter};
use crate::openapi::ApiDoc;
use crate::services::hotel_client::HotelClient;
use crate::services::hrm_client::HrmClient;
use crate::utils::mailer::Mailer;
use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderName, HeaderValue, Method};
use axum::middleware::from_fn_with_state;
use axum::routing::{delete, get, patch, post, put};
use axum::{Extension, Router};
use sqlx::PgPool;
use std::time::Duration;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
    pub mailer: Mailer,
    pub exchange_rates: services::exchange_rate_service::ExchangeRateService,
    pub chat_hub: services::chat_hub::ChatHub,
}

pub fn build_router(state: AppState) -> Router {
    let is_prod = state.config.app_env.eq_ignore_ascii_case("production");

    // Fail-closed CORS: never allow wildcard origins.
    let origins: Vec<HeaderValue> = if state.config.cors_origins.is_empty() {
        vec![HeaderValue::from_static("http://localhost:3000")]
    } else {
        let parsed: Vec<HeaderValue> = state
            .config
            .cors_origins
            .iter()
            .filter(|o| o.trim() != "*")
            .filter_map(|o| o.parse::<HeaderValue>().ok())
            .collect();
        if parsed.is_empty() {
            vec![HeaderValue::from_static("http://localhost:3000")]
        } else {
            parsed
        }
    };
    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]);

    let auth_limiter = RateLimiter::with_proxy_trust(
        state.config.auth_rate_limit_per_minute,
        Duration::from_secs(60),
        state.config.trust_proxy,
    )
    .with_web_proxy_secret(state.config.web_proxy_secret.as_deref());
    let write_limiter = RateLimiter::with_proxy_trust(
        state.config.write_rate_limit_per_minute,
        Duration::from_secs(60),
        state.config.trust_proxy,
    )
    .with_web_proxy_secret(state.config.web_proxy_secret.as_deref());
    let global_limiter = RateLimiter::with_proxy_trust(
        state.config.rate_limit_per_minute,
        Duration::from_secs(60),
        state.config.trust_proxy,
    )
    .with_web_proxy_secret(state.config.web_proxy_secret.as_deref());

    let auth_routes = Router::new()
        .route("/register", post(handlers::auth::register))
        .route("/login", post(handlers::auth::login))
        .route("/hrm", post(handlers::auth::login_with_hrm))
        .route("/refresh", post(handlers::auth::refresh))
        .route("/logout", post(handlers::auth::logout))
        .route("/forgot-password", post(handlers::auth::forgot_password))
        .route("/reset-password", post(handlers::auth::reset_password))
        .route("/change-password", put(handlers::auth::change_password))
        .route("/delete-account", post(handlers::auth::delete_account))
        .route(
            "/request-email-verification",
            post(handlers::auth::request_email_verification),
        )
        .route("/verify-email", post(handlers::auth::verify_email))
        .layer(from_fn_with_state(auth_limiter, rate_limit_middleware))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store, no-cache, must-revalidate"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::PRAGMA,
            HeaderValue::from_static("no-cache"),
        ));

    let admin_routes = Router::new()
        .route("/overview", get(handlers::admin::overview))
        .route("/users", get(handlers::admin::list_users))
        .route("/users/{id}/role", patch(handlers::admin::update_user_role))
        .route("/users/{id}/link-hrm", post(handlers::admin::link_hrm))
        .route(
            "/users/{id}/verify-agent",
            patch(handlers::admin::verify_agent),
        )
        .route("/users/{id}/suspend", patch(handlers::admin::suspend_user))
        .route(
            "/role-applications",
            get(handlers::roles::list_applications),
        )
        .route(
            "/role-applications/{id}",
            patch(handlers::roles::decide_application),
        )
        .route("/properties", get(handlers::admin::list_properties))
        .route(
            "/properties/{id}/review",
            patch(handlers::admin::review_property),
        )
        .route(
            "/properties/{id}/verify",
            patch(handlers::admin::verify_property),
        )
        .route(
            "/properties/{id}/feature",
            patch(handlers::admin::feature_property),
        )
        .route("/properties/{id}", delete(handlers::admin::delete_property))
        .route("/reports", get(handlers::admin::list_reports))
        .route("/reports/{id}", patch(handlers::admin::update_report))
        .route("/chat-reports", get(handlers::admin::list_chat_reports))
        .route(
            "/chat-reports/{id}",
            patch(handlers::admin::update_chat_report),
        )
        .route("/audit-logs", get(handlers::admin::list_audit_logs))
        .route("/boost-orders", get(handlers::boosts::list_for_admin))
        .route("/boost-orders/{id}", patch(handlers::boosts::decide))
        .route(
            "/system/settings",
            put(handlers::admin::update_system_settings),
        )
        .route(
            "/bank-rates",
            get(handlers::admin::list_bank_rates).post(handlers::admin::create_bank_rate),
        )
        .route(
            "/bank-rates/{id}",
            put(handlers::admin::update_bank_rate).delete(handlers::admin::delete_bank_rate),
        )
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store, no-cache, must-revalidate"),
        ));

    let upload_images_route = Router::new()
        .route("/uploads/images", post(handlers::uploads::upload_images))
        .layer(DefaultBodyLimit::max(26 * 1024 * 1024))
        .layer(from_fn_with_state(
            write_limiter.clone(),
            rate_limit_middleware,
        ));

    let upload_avatar_route = Router::new()
        .route("/users/me/avatar", post(handlers::users::upload_avatar))
        .layer(DefaultBodyLimit::max(6 * 1024 * 1024))
        .layer(from_fn_with_state(
            write_limiter.clone(),
            rate_limit_middleware,
        ));

    let upload_hotel_slip_route = Router::new()
        .route(
            "/hotel-bookings/{id}/slips",
            post(handlers::hotels::send_slip),
        )
        .layer(DefaultBodyLimit::max(6 * 1024 * 1024))
        .layer(from_fn_with_state(
            write_limiter.clone(),
            rate_limit_middleware,
        ));

    let upload_boost_slip_route = Router::new()
        .route("/boost-orders/{id}/slip", post(handlers::boosts::send_slip))
        .layer(DefaultBodyLimit::max(6 * 1024 * 1024))
        .layer(from_fn_with_state(
            write_limiter.clone(),
            rate_limit_middleware,
        ));

    let upload_rental_routes = Router::new()
        .route("/rentals/{id}/files", post(handlers::rentals::add_file))
        .route(
            "/rental-bills/{id}/slip",
            post(handlers::rentals::send_slip).get(handlers::rentals::get_slip),
        )
        .route("/rentals/{id}/repairs", post(handlers::rentals::create_repair))
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .layer(from_fn_with_state(
            write_limiter.clone(),
            rate_limit_middleware,
        ));

    let rate_limited_write_routes = Router::new()
        .route("/rentals/{id}/invite", post(handlers::rentals::invite))
        .route(
            "/rentals/invitations/look",
            post(handlers::rentals::look_at_invite),
        )
        .route(
            "/rentals/invitations/accept",
            post(handlers::rentals::join),
        )
        .route("/hotel-bookings", post(handlers::hotels::create_booking))
        .route(
            "/hotel-bookings/{id}/cancel",
            post(handlers::hotels::cancel_booking),
        )
        .route(
            "/properties/{id}/report",
            post(handlers::reports::report_property),
        )
        .route(
            "/properties/{id}/share",
            post(handlers::properties::record_share),
        )
        .route(
            "/properties/{id}/boost-orders",
            post(handlers::boosts::order),
        )
        .route(
            "/properties/{id}/boost",
            post(handlers::agents::boost_property),
        )
        .route(
            "/properties/{id}/inquiries",
            post(handlers::inquiries::create_inquiry),
        )
        .route(
            "/agents/{id}/reviews",
            post(handlers::crm::upsert_agent_review),
        )
        .route("/crm/leads", post(handlers::crm::create_lead))
        .route("/role-applications", post(handlers::roles::apply))
        .route("/agency/members", post(handlers::agency::invite_member))
        .route("/chat/rooms", post(handlers::chat::create_room))
        .route(
            "/chat/rooms/{id}/messages",
            post(handlers::chat::send_message),
        )
        .route(
            "/chat/rooms/{id}/report",
            post(handlers::chat::report_room),
        )
        .route("/chat/blocks", post(handlers::chat::block_user))
        .route("/chat/ws-ticket", post(handlers::chat::issue_ws_ticket))
        .route(
            "/notifications/devices",
            post(handlers::alerts::register_push_device),
        )
        .route("/subscriptions", post(handlers::subscriptions::subscribe))
        .route(
            "/subscriptions/confirm",
            post(handlers::subscriptions::confirm),
        )
        .route(
            "/subscriptions/unsubscribe",
            post(handlers::subscriptions::unsubscribe),
        )
        .layer(from_fn_with_state(write_limiter, rate_limit_middleware));

    let api_v1 = Router::new()
        .route("/system/status", get(handlers::health::system_status))
        .nest("/auth", auth_routes)
        .nest("/admin", admin_routes)
        .merge(upload_images_route)
        .merge(upload_avatar_route)
        .merge(upload_hotel_slip_route)
        .merge(upload_boost_slip_route)
        .merge(upload_rental_routes)
        .route(
            "/rentals",
            get(handlers::rentals::list).post(handlers::rentals::create),
        )
        .route(
            "/rentals/{id}",
            get(handlers::rentals::get)
                .put(handlers::rentals::update)
                .delete(handlers::rentals::remove),
        )
        .route("/rentals/{id}/end", post(handlers::rentals::end))
        .route(
            "/rentals/{id}/tenant",
            delete(handlers::rentals::unlink_tenant),
        )
        .route(
            "/rentals/{id}/files/{file_id}",
            get(handlers::rentals::get_file).delete(handlers::rentals::remove_file),
        )
        .route("/rentals/{id}/bills", post(handlers::rentals::create_bill))
        .route(
            "/rental-bills/{id}",
            get(handlers::rentals::get_bill)
                .put(handlers::rentals::update_bill)
                .delete(handlers::rentals::cancel_bill),
        )
        .route(
            "/rental-bills/{id}/decide",
            post(handlers::rentals::decide_bill),
        )
        .route("/rental-bills/{id}/paid", post(handlers::rentals::mark_paid))
        .route(
            "/rental-repairs/{id}",
            patch(handlers::rentals::answer_repair),
        )
        .route(
            "/rental-repairs/{id}/photos/{photo_id}",
            get(handlers::rentals::repair_photo),
        )
        .route("/boost-orders", get(handlers::boosts::mine))
        .route("/boost-orders/{id}", delete(handlers::boosts::cancel))
        .merge(rate_limited_write_routes)
        .route("/crm/leads", get(handlers::crm::list_leads))
        .route(
            "/role-applications/mine",
            get(handlers::roles::my_application),
        )
        .route(
            "/agency",
            get(handlers::agency::get_agency).put(handlers::agency::rename_agency),
        )
        .route(
            "/agency/members/{user_id}",
            delete(handlers::agency::remove_member),
        )
        .route(
            "/agency/invitations",
            get(handlers::agency::list_invitations),
        )
        .route(
            "/agency/invitations/{agency_id}",
            post(handlers::agency::answer_invitation),
        )
        .route("/agency/leads", get(handlers::agency::list_team_leads))
        .route(
            "/agency/leads/{id}/transfer",
            post(handlers::agency::transfer_lead),
        )
        .route(
            "/crm/leads/{id}",
            patch(handlers::crm::update_lead).delete(handlers::crm::delete_lead),
        )
        .route("/crm/calendar", get(handlers::crm::list_calendar))
        .route("/crm/calendar.ics", get(handlers::crm::export_calendar_ics))
        .route("/chat/rooms", get(handlers::chat::list_rooms))
        .route(
            "/chat/rooms/{id}/messages",
            get(handlers::chat::list_messages),
        )
        .route(
            "/chat/rooms/{id}/messages/{msg_id}/viewing",
            patch(handlers::chat::update_viewing_card),
        )
        .route("/chat/rooms/{id}/read", post(handlers::chat::mark_read))
        .route("/chat/blocks", get(handlers::chat::list_blocks))
        .route(
            "/chat/blocks/{user_id}",
            delete(handlers::chat::unblock_user),
        )
        .route("/chat/ws", get(handlers::chat::ws_handler))
        .route("/agents", get(handlers::agents::list_agents))
        .route("/agents/{id}", get(handlers::agents::get_agent))
        .route("/agents/{id}/reviews", get(handlers::crm::list_agent_reviews))
        .route(
            "/users/me",
            get(handlers::users::get_me).put(handlers::users::update_me),
        )
        .route(
            "/properties",
            get(handlers::properties::list_properties).post(handlers::properties::create_property),
        )
        .route(
            "/properties/recommended",
            get(handlers::properties::recommended_properties),
        )
        .route("/properties/sitemap", get(handlers::properties::sitemap))
        .route("/properties/mine", get(handlers::properties::my_properties))
        .route(
            "/properties/mine/analytics",
            get(handlers::properties::owner_analytics),
        )
        .route(
            "/properties/{id_or_slug}/market-stats",
            get(handlers::agents::market_stats),
        )
        .route(
            "/properties/{id_or_slug}/price-history",
            get(handlers::properties::price_history),
        )
        .route(
            "/properties/{id_or_slug}/similar",
            get(handlers::properties::similar_properties),
        )
        .route(
            "/properties/{id_or_slug}",
            get(handlers::properties::get_property)
                .put(handlers::properties::update_property)
                .delete(handlers::properties::delete_property),
        )
        .route(
            "/properties/{id}/status",
            patch(handlers::properties::update_status),
        )
        .route(
            "/properties/{id}/still-available",
            post(handlers::properties::still_available),
        )
        .route(
            "/properties/{id}/inquiries",
            get(handlers::inquiries::list_inquiries),
        )
        .route("/inquiries/mine", get(handlers::inquiries::my_inquiries))
        .route(
            "/inquiries/{id}/replies",
            get(handlers::inquiries::list_replies).post(handlers::inquiries::create_reply),
        )
        .route(
            "/inquiries/{id}/appointment",
            patch(handlers::inquiries::update_appointment),
        )
        .route(
            "/saved-searches",
            get(handlers::alerts::list_saved_searches).post(handlers::alerts::create_saved_search),
        )
        .route(
            "/saved-searches/{id}",
            delete(handlers::alerts::delete_saved_search),
        )
        .route("/users/me/locale", put(handlers::users::update_locale))
        .route("/notifications", get(handlers::alerts::list_notifications))
        .route(
            "/notifications/push-config",
            get(handlers::alerts::push_config),
        )
        .route(
            "/notifications/devices",
            get(handlers::alerts::list_push_devices),
        )
        .route(
            "/notifications/devices/{id}",
            delete(handlers::alerts::delete_push_device),
        )
        .route(
            "/notifications/read-all",
            post(handlers::alerts::mark_all_notifications_read),
        )
        .route(
            "/notifications/{id}/read",
            patch(handlers::alerts::mark_notification_read),
        )
        .route("/hotels", get(handlers::hotels::hotel_info))
        .route("/hotels/search", get(handlers::hotels::search_rooms))
        .route("/hotel-bookings", get(handlers::hotels::list_bookings))
        .route("/hotel-bookings/{id}", get(handlers::hotels::get_booking))
        .route(
            "/hotel-bookings/{id}/promptpay-qr",
            get(handlers::hotels::booking_qr),
        )
        .route(
            "/hotel-bookings/{id}/cancellation-quote",
            get(handlers::hotels::cancellation_quote),
        )
        .route("/favorites", get(handlers::favorites::list_favorites))
        .route(
            "/favorites/{property_id}",
            post(handlers::favorites::add_favorite).delete(handlers::favorites::remove_favorite),
        )
        .route("/reference/provinces", get(handlers::reference::provinces))
        .route("/reference/options", get(handlers::reference::options))
        .route(
            "/reference/price-estimate",
            get(handlers::agents::price_estimate),
        )
        .route(
            "/reference/exchange-rates",
            get(handlers::reference::exchange_rates),
        )
        .route(
            "/reference/bank-rates",
            get(handlers::reference::bank_rates),
        )
        .route(
            "/reference/transit-stations",
            get(handlers::reference::transit_stations),
        )
        .layer(Extension(HotelClient::from_config(&state.config)))
        .layer(Extension(HrmClient::from_config(&state.config)))
        .layer(from_fn_with_state(global_limiter, rate_limit_middleware));

    let upload_service = Router::new()
        .fallback_service(ServeDir::new(&state.config.upload_dir))
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'none'; sandbox"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("cross-origin-resource-policy"),
            HeaderValue::from_static("cross-origin"),
        ));

    let mut router = Router::new()
        .route("/health", get(handlers::health::liveness))
        .route("/health/ready", get(handlers::health::readiness))
        .nest("/api/v1", api_v1)
        .nest("/uploads", upload_service);

    if state.config.enable_swagger {
        router =
            router.merge(SwaggerUi::new("/docs").url("/api/v1/openapi.json", ApiDoc::openapi()));
    }

    router = router
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
        ));

    if is_prod {
        router = router.layer(SetResponseHeaderLayer::overriding(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        ));
    }

    router.with_state(state)
}
