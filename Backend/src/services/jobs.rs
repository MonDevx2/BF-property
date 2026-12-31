//! Work that happens by the clock and not because someone asked.

use crate::config::Config;
use crate::services::{listing_check_service, newsletter_service, rental_bill_service, rental_service};
use crate::utils::mailer::Mailer;
use chrono::Utc;
use sqlx::PgPool;
use std::time::Duration;

const EVERY: Duration = Duration::from_secs(600);

/// Each job decides by itself whether it is due and remembers in the database what it has done,
/// so a restart neither repeats nor skips anything.
pub async fn run_once(pool: &PgPool, config: &Config, mailer: &Mailer) {
    let now = Utc::now();
    if let Err(e) = newsletter_service::send_weekly_issue(pool, config, mailer, now).await {
        tracing::error!(error = %e, "The newsletter did not go out");
    }
    if let Err(e) = listing_check_service::run(pool, mailer, config.listing_check_days).await {
        tracing::error!(error = %e, "Could not ask owners about their listings");
    }
    if let Err(e) = rental_bill_service::run(pool, mailer, rental_service::today()).await {
        tracing::error!(error = %e, "Could not write the rent bills");
    }
}

pub fn start(pool: PgPool, config: Config, mailer: Mailer) {
    tokio::spawn(async move {
        loop {
            run_once(&pool, &config, &mailer).await;
            tokio::time::sleep(EVERY).await;
        }
    });
}
