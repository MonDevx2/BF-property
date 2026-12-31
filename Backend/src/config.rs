use crate::utils::promptpay::is_valid_id;
use std::env;
use std::path::PathBuf;

/// Where the money for a boost goes, and the price in baht
#[derive(Debug, Clone)]
pub struct BoostSale {
    pub promptpay_id: String,
    pub price: i32,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub app_env: String,
    pub database_url: String,
    pub api_host: String,
    pub api_port: u16,
    pub jwt_secret: String,
    pub jwt_access_expires_secs: i64,
    pub jwt_refresh_expires_days: i64,
    pub cors_origins: Vec<String>,
    pub upload_dir: PathBuf,
    pub seed_assets_dir: PathBuf,
    pub public_base_url: String,
    /// Where people open the web app. Links in mails and push alerts start with it.
    pub web_base_url: String,
    pub seed_demo_data: bool,
    pub rate_limit_per_minute: u64,
    pub auth_rate_limit_per_minute: u64,
    pub write_rate_limit_per_minute: u64,
    pub trust_proxy: bool,
    pub web_proxy_secret: Option<String>,
    pub enable_swagger: bool,
    /// New listings wait for a moderator before they go public.
    pub listing_review: bool,
    /// BFhotel behind BF-API-GATEWAY. Without both values, hotel booking is off.
    pub bfhotel_api_url: Option<String>,
    pub bfhotel_api_key: Option<String>,
    /// BF-HRM behind BF-API-GATEWAY, for staff who sign in with their BF-HRM account. Both or neither.
    pub hrm_api_url: Option<String>,
    pub hrm_service_key: Option<String>,
    pub smtp_host: Option<String>,
    pub smtp_port: u16,
    pub smtp_user: Option<String>,
    pub smtp_pass: Option<String>,
    pub smtp_from: String,
    /// The key file of a Firebase project. Android and iOS only take push alerts through Firebase.
    pub fcm_service_account_file: Option<PathBuf>,
    /// Days until an owner is asked whether a listing is still available. 0 never asks.
    pub listing_check_days: i32,
    /// Boosts cost money when set, and are free for agents when not
    pub boost_sale: Option<BoostSale>,
    /// The day of the weekly newsletter, 1 for Monday to 7 for Sunday. Off when not set.
    pub newsletter_weekday: Option<u32>,
    /// Set by tests only: a push service on this computer
    pub push_test_host: Option<String>,
}

impl Config {
    pub fn from_env() -> Self {
        // Without a setting, start in the strict mode. .env.example sets "development" for local work.
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "production".to_string());
        let is_prod = app_env.eq_ignore_ascii_case("production");
        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| {
            "postgres://bfproperty:bfproperty@localhost:5432/bfproperty".to_string()
        });
        let api_host = env::var("API_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let api_port = env::var("API_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);
        let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| {
            "dev-only-insecure-secret-change-before-production-32chars".to_string()
        });
        let jwt_access_expires_secs = env::var("JWT_ACCESS_EXPIRES_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3600);
        let jwt_refresh_expires_days = env::var("JWT_REFRESH_EXPIRES_DAYS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        let cors_origins = env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| {
                "http://localhost:3000,http://127.0.0.1:3000,http://localhost:8080".to_string()
            })
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let upload_dir =
            PathBuf::from(env::var("UPLOAD_DIR").unwrap_or_else(|_| "./uploads".to_string()));
        let seed_assets_dir = PathBuf::from(
            env::var("SEED_ASSETS_DIR").unwrap_or_else(|_| "./seed_assets".to_string()),
        );
        let public_base_url =
            env::var("PUBLIC_BASE_URL").unwrap_or_else(|_| format!("http://localhost:{api_port}"));
        let web_base_url = env::var("SITE_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "http://localhost:3000".to_string());
        let seed_demo_data = env::var("SEED_DEMO_DATA")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(app_env == "development");
        let rate_limit_per_minute = env::var("RATE_LIMIT_PER_MINUTE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(120);
        let auth_rate_limit_per_minute = env::var("AUTH_RATE_LIMIT_PER_MINUTE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(20);
        let write_rate_limit_per_minute = env::var("WRITE_RATE_LIMIT_PER_MINUTE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        let trust_proxy = env::var("TRUST_PROXY")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);
        let web_proxy_secret = env::var("WEB_PROXY_SECRET")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let enable_swagger = env::var("ENABLE_SWAGGER")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(!is_prod);
        let listing_review = env::var("LISTING_REVIEW")
            .map(|v| !matches!(v.to_lowercase().as_str(), "0" | "false" | "no"))
            .unwrap_or(true);
        let bfhotel_api_url = env::var("BFHOTEL_API_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());
        let bfhotel_api_key = env::var("BFHOTEL_API_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let smtp_host = env::var("SMTP_HOST")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let smtp_port = env::var("SMTP_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1025);
        let smtp_user = env::var("SMTP_USER")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let smtp_pass = env::var("SMTP_PASS")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let smtp_from =
            env::var("SMTP_FROM").unwrap_or_else(|_| "noreply@bf-property.local".to_string());

        Self {
            app_env,
            database_url,
            api_host,
            api_port,
            jwt_secret,
            jwt_access_expires_secs,
            jwt_refresh_expires_days,
            cors_origins,
            upload_dir,
            seed_assets_dir,
            public_base_url,
            web_base_url,
            seed_demo_data,
            rate_limit_per_minute,
            auth_rate_limit_per_minute,
            write_rate_limit_per_minute,
            trust_proxy,
            web_proxy_secret,
            enable_swagger,
            listing_review,
            bfhotel_api_url,
            bfhotel_api_key,
            hrm_api_url: env::var("HRM_API_URL")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            hrm_service_key: env::var("HRM_SERVICE_KEY")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            smtp_host,
            smtp_port,
            smtp_user,
            smtp_pass,
            smtp_from,
            fcm_service_account_file: env::var("FCM_SERVICE_ACCOUNT_FILE")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .map(PathBuf::from),
            listing_check_days: env::var("LISTING_CHECK_DAYS")
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(60),
            boost_sale: env::var("BOOST_PROMPTPAY_ID")
                .ok()
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty())
                .map(|promptpay_id| BoostSale {
                    promptpay_id,
                    // A missing price becomes 0, which validate_security refuses
                    price: env::var("BOOST_PRICE")
                        .ok()
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0),
                }),
            newsletter_weekday: env::var("NEWSLETTER_WEEKDAY")
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .filter(|day| (1..=7).contains(day)),
            push_test_host: None,
        }
    }

    pub fn hotels_enabled(&self) -> bool {
        self.bfhotel_api_url.is_some() && self.bfhotel_api_key.is_some()
    }

    pub fn validate_security(&self) -> Result<(), String> {
        if self.bfhotel_api_url.is_some() != self.bfhotel_api_key.is_some() {
            return Err(
                "Set both BFHOTEL_API_URL and BFHOTEL_API_KEY, or neither of them".to_string(),
            );
        }
        if self.hrm_api_url.is_some() != self.hrm_service_key.is_some() {
            return Err("Set both HRM_API_URL and HRM_SERVICE_KEY, or neither of them".to_string());
        }
        if let Some(sale) = &self.boost_sale {
            if !is_valid_id(&sale.promptpay_id) {
                return Err("BOOST_PROMPTPAY_ID must be a mobile number, a 13-digit tax ID or a 15-digit e-wallet".to_string());
            }
            if sale.price < 1 {
                return Err("Set BOOST_PRICE to the price of a boost in whole baht".to_string());
            }
        }
        if self.app_env.eq_ignore_ascii_case("production") {
            let secret_lower = self.jwt_secret.to_ascii_lowercase();
            if self.jwt_secret.len() < 32
                || secret_lower.contains("dev-only")
                || secret_lower.contains("insecure")
                || secret_lower.contains("change-")
                || secret_lower.contains("secret-key")
            {
                return Err(
                    "Production JWT_SECRET must be at least 32 characters and not a default placeholder"
                        .to_string(),
                );
            }
            if self.cors_origins.is_empty() || self.cors_origins.iter().any(|o| o.trim() == "*") {
                return Err(
                    "Production CORS_ORIGINS must be explicitly configured without wildcards"
                        .to_string(),
                );
            }
            if self.web_proxy_secret.as_ref().is_some_and(|s| s.len() < 32) {
                return Err(
                    "Production WEB_PROXY_SECRET must be at least 32 characters".to_string()
                );
            }
            if self.seed_demo_data {
                return Err(
                    "SEED_DEMO_DATA must be false in production to avoid default credentials"
                        .to_string(),
                );
            }
        }
        Ok(())
    }

    pub fn for_test(database_url: String, upload_dir: PathBuf) -> Self {
        Self {
            app_env: "test".to_string(),
            database_url,
            api_host: "127.0.0.1".to_string(),
            api_port: 0,
            jwt_secret: "test-jwt-secret-key-must-be-at-least-32-bytes-long!".to_string(),
            jwt_access_expires_secs: 3600,
            jwt_refresh_expires_days: 7,
            cors_origins: vec!["http://localhost:3000".to_string()],
            upload_dir,
            seed_assets_dir: PathBuf::from("./seed_assets"),
            public_base_url: "http://localhost:8080".to_string(),
            web_base_url: "http://localhost:3000".to_string(),
            seed_demo_data: false,
            rate_limit_per_minute: 1000,
            auth_rate_limit_per_minute: 1000,
            write_rate_limit_per_minute: 1000,
            trust_proxy: false,
            web_proxy_secret: None,
            enable_swagger: true,
            // Tests of other features publish straight away; the review tests turn this on.
            listing_review: false,
            bfhotel_api_url: None,
            bfhotel_api_key: None,
            hrm_api_url: None,
            hrm_service_key: None,
            smtp_host: None,
            smtp_port: 1025,
            smtp_user: None,
            smtp_pass: None,
            smtp_from: "noreply@bf-property.local".to_string(),
            fcm_service_account_file: None,
            listing_check_days: 60,
            boost_sale: None,
            newsletter_weekday: None,
            push_test_host: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prod_config() -> Config {
        let mut c = Config::for_test("postgres://u:p@db/app".into(), PathBuf::from("./uploads"));
        c.app_env = "production".into();
        c.jwt_secret = "9f7a3c2e1b8d4056a7c9e2f4b6d8013579acefdb13579bdf".into();
        c.cors_origins = vec!["https://app.bf-property.example".into()];
        c.seed_demo_data = false;
        c
    }

    #[test]
    fn accepts_strong_production_config() {
        assert!(prod_config().validate_security().is_ok());
    }

    #[test]
    fn rejects_weak_or_placeholder_production_jwt_secret() {
        let mut c = prod_config();
        c.jwt_secret = "short".into();
        assert!(c.validate_security().is_err());

        c.jwt_secret = "dev-only-insecure-secret-change-before-production-32chars".into();
        assert!(c.validate_security().is_err());
    }

    #[test]
    fn rejects_short_web_proxy_secret() {
        let mut c = prod_config();
        c.web_proxy_secret = Some("short".into());
        assert!(c.validate_security().is_err());
    }

    #[test]
    fn hotel_booking_needs_both_values() {
        let mut c = prod_config();
        c.bfhotel_api_url = Some("http://bf-gateway:8090/hotel".into());
        assert!(c.validate_security().is_err());
        assert!(!c.hotels_enabled());

        c.bfhotel_api_key = Some("a-key-shared-with-the-hotel".into());
        assert!(c.validate_security().is_ok());
        assert!(c.hotels_enabled());
    }

    #[test]
    fn rejects_wildcard_cors_and_seed_in_production() {
        let mut c = prod_config();
        c.cors_origins = vec!["*".into()];
        assert!(c.validate_security().is_err());

        c.cors_origins = vec![];
        assert!(c.validate_security().is_err());

        let mut c2 = prod_config();
        c2.seed_demo_data = true;
        assert!(c2.validate_security().is_err());
    }
}
