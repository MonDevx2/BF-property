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
use crate::utils::mailer::Mailer;
use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderValue, Method};
use axum::middleware::from_fn_with_state;
use axum::routing::{get, patch, post, put};
use axum::Router;
use sqlx::PgPool;
use std::time::Duration;
use tower_http::cors::{Any, CorsLayer};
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
}

pub fn build_router(state: AppState) -> Router {
    let cors = if state.config.cors_origins.is_empty() {
        CorsLayer::new().allow_origin(Any)
    } else {
        let origins: Vec<HeaderValue> = state
            .config
            .cors_origins
            .iter()
            .filter_map(|o| o.parse::<HeaderValue>().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_credentials(true)
    }
    .allow_methods([
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
        Method::OPTIONS,
    ])
    .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]);

    let rate_limiter = RateLimiter::new(
        state.config.rate_limit_per_minute,
        Duration::from_secs(60),
    );

    let auth_routes = Router::new()
        .route("/register", post(handlers::auth::register))
        .route("/login", post(handlers::auth::login))
        .route("/refresh", post(handlers::auth::refresh))
        .route("/logout", post(handlers::auth::logout))
        .route("/forgot-password", post(handlers::auth::forgot_password))
        .route("/reset-password", post(handlers::auth::reset_password))
        .route("/change-password", put(handlers::auth::change_password))
        .layer(from_fn_with_state(rate_limiter, rate_limit_middleware));

    let api_v1 = Router::new()
        .route("/system/status", get(handlers::health::system_status))
        .nest("/auth", auth_routes)
        .route("/users/me", get(handlers::users::get_me).put(handlers::users::update_me))
        .route("/users/me/avatar", post(handlers::users::upload_avatar))
        .route(
            "/properties",
            get(handlers::properties::list_properties).post(handlers::properties::create_property),
        )
        .route(
            "/properties/recommended",
            get(handlers::properties::recommended_properties),
        )
        .route("/properties/mine", get(handlers::properties::my_properties))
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
            "/properties/{id}/inquiries",
            post(handlers::inquiries::create_inquiry).get(handlers::inquiries::list_inquiries),
        )
        .route("/uploads/images", post(handlers::uploads::upload_images))
        .route("/favorites", get(handlers::favorites::list_favorites))
        .route(
            "/favorites/{property_id}",
            post(handlers::favorites::add_favorite).delete(handlers::favorites::remove_favorite),
        )
        .route("/subscriptions", post(handlers::subscriptions::subscribe))
        .route("/reference/provinces", get(handlers::reference::provinces))
        .route("/reference/options", get(handlers::reference::options))
        .route(
            "/reference/exchange-rates",
            get(handlers::reference::exchange_rates),
        );

    let upload_service = ServeDir::new(&state.config.upload_dir);

    Router::new()
        .route("/health", get(handlers::health::liveness))
        .route("/health/ready", get(handlers::health::readiness))
        .nest("/api/v1", api_v1)
        .nest_service("/uploads", upload_service)
        .merge(SwaggerUi::new("/docs").url("/api/v1/openapi.json", ApiDoc::openapi()))
        .layer(DefaultBodyLimit::max(30 * 1024 * 1024))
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
        .with_state(state)
}
