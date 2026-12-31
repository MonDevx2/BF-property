use bf_property_api::config::Config;
use bf_property_api::services::hotel_client::HotelClient;
use bf_property_api::services::hrm_client::HrmClient;
use bf_property_api::services::{
    hotel_booking_service, jobs, push_service, role_service, staff_service,
};
use bf_property_api::utils::mailer::Mailer;
use bf_property_api::{build_router, db, AppState};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,bf_property_api=debug")),
        )
        .init();

    let config = Config::from_env();
    config
        .validate_security()
        .expect("Security configuration check failed");

    tokio::fs::create_dir_all(&config.upload_dir)
        .await
        .expect("Failed to create upload directory");

    let pool = db::create_pool(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL database");

    db::run_migrations(&pool)
        .await
        .expect("Failed to run PostgreSQL migrations");

    // bf-property-api make-admin someone@example.com
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(command) = args.first() {
        let done = match (command.as_str(), args.get(1)) {
            ("make-admin", Some(email)) => role_service::make_admin(&pool, email)
                .await
                .map(|()| println!("{email} is an admin now. They need to sign in again.")),
            _ => {
                eprintln!("Usage: bf-property-api [make-admin EMAIL]");
                std::process::exit(2);
            }
        };
        if let Err(e) = done {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }

    if config.seed_demo_data {
        db::seed_demo_data(&pool, &config.seed_assets_dir, &config.upload_dir).await;
    }

    let mailer = Mailer::from_config(&config);
    let exchange_rates =
        bf_property_api::services::exchange_rate_service::ExchangeRateService::new();
    let chat_hub = bf_property_api::services::chat_hub::ChatHub::new();
    hotel_booking_service::start_sync(
        pool.clone(),
        HotelClient::from_config(&config),
        mailer.clone(),
    );
    staff_service::start_sync(pool.clone(), HrmClient::from_config(&config));
    push_service::start(pool.clone(), &config, mailer.clone());
    jobs::start(pool.clone(), config.clone(), mailer.clone());
    let state = AppState {
        pool,
        config: config.clone(),
        mailer,
        exchange_rates,
        chat_hub,
    };

    let app = build_router(state);
    let addr: SocketAddr = format!("{}:{}", config.api_host, config.api_port)
        .parse()
        .expect("Invalid API_HOST:API_PORT address");

    tracing::info!("BF-property API listening on http://{addr}");
    if config.enable_swagger {
        tracing::info!("Swagger UI available at http://{addr}/docs");
    }

    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("Server error");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Graceful shutdown signal received");
}
