use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use utoipa::ToSchema;

const PRIMARY_URL: &str = "https://open.er-api.com/v6/latest/THB";
const SECONDARY_URL: &str = "https://api.frankfurter.dev/v1/latest?base=THB&symbols=USD,CNY";
const LIVE_TTL_SECS: u64 = 600;
const FALLBACK_TTL_SECS: u64 = 60;
const FALLBACK_USD: f64 = 0.0294;
const FALLBACK_CNY: f64 = 0.206;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExchangeRatesDto {
    pub base: String,
    pub rates: HashMap<String, f64>,
    pub thb_per_unit: HashMap<String, f64>,
    pub source: String,
    pub is_live: bool,
    pub updated_at: DateTime<Utc>,
    pub ttl_seconds: u64,
}

#[derive(Clone)]
struct CachedRates {
    dto: ExchangeRatesDto,
    fetched_at: Instant,
    ttl: Duration,
}

#[derive(Clone)]
pub struct ExchangeRateService {
    client: reqwest::Client,
    cache: Arc<RwLock<Option<CachedRates>>>,
}

impl Default for ExchangeRateService {
    fn default() -> Self {
        Self::new()
    }
}

impl ExchangeRateService {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(6))
            .user_agent("BF-property-API/2.0")
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            cache: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn get_rates(&self, force_refresh: bool) -> ExchangeRatesDto {
        {
            let guard = self.cache.read().await;
            if let Some(cached) = guard.as_ref() {
                let elapsed = cached.fetched_at.elapsed();
                if (!force_refresh && elapsed < cached.ttl)
                    || (force_refresh && elapsed < Duration::from_secs(FALLBACK_TTL_SECS))
                {
                    return cached.dto.clone();
                }
            }
        }

        let live = match self.fetch_primary().await {
            Some(dto) => Some(dto),
            None => self.fetch_secondary().await,
        };

        let mut guard = self.cache.write().await;
        if let Some(dto) = live {
            *guard = Some(CachedRates {
                dto: dto.clone(),
                fetched_at: Instant::now(),
                ttl: Duration::from_secs(LIVE_TTL_SECS),
            });
            return dto;
        }

        if let Some(stale) = guard.as_ref() {
            let mut dto = stale.dto.clone();
            dto.is_live = false;
            return dto;
        }

        let fallback = build_dto(FALLBACK_USD, FALLBACK_CNY, "fallback", false, Utc::now());
        *guard = Some(CachedRates {
            dto: fallback.clone(),
            fetched_at: Instant::now(),
            ttl: Duration::from_secs(FALLBACK_TTL_SECS),
        });
        fallback
    }

    async fn fetch_primary(&self) -> Option<ExchangeRatesDto> {
        let res = self.client.get(PRIMARY_URL).send().await.ok()?;
        if !res.status().is_success() {
            return None;
        }
        let body: Value = res.json().await.ok()?;
        parse_open_er_api(&body, Utc::now())
    }

    async fn fetch_secondary(&self) -> Option<ExchangeRatesDto> {
        let res = self.client.get(SECONDARY_URL).send().await.ok()?;
        if !res.status().is_success() {
            return None;
        }
        let body: Value = res.json().await.ok()?;
        parse_frankfurter(&body, Utc::now())
    }
}

fn is_valid_rate(val: f64) -> bool {
    val.is_finite() && val > 0.0 && val < 10_000.0
}

fn round_decimals(val: f64, decimals: u32) -> f64 {
    let factor = 10_f64.powi(decimals as i32);
    (val * factor).round() / factor
}

pub fn build_dto(
    usd: f64,
    cny: f64,
    source: &str,
    is_live: bool,
    updated_at: DateTime<Utc>,
) -> ExchangeRatesDto {
    let mut rates = HashMap::new();
    rates.insert("THB".to_string(), 1.0);
    rates.insert("USD".to_string(), round_decimals(usd, 6));
    rates.insert("CNY".to_string(), round_decimals(cny, 6));

    let mut thb_per_unit = HashMap::new();
    thb_per_unit.insert("THB".to_string(), 1.0);
    thb_per_unit.insert("USD".to_string(), round_decimals(1.0 / usd, 4));
    thb_per_unit.insert("CNY".to_string(), round_decimals(1.0 / cny, 4));

    ExchangeRatesDto {
        base: "THB".to_string(),
        rates,
        thb_per_unit,
        source: source.to_string(),
        is_live,
        updated_at,
        ttl_seconds: LIVE_TTL_SECS,
    }
}

pub fn parse_open_er_api(body: &Value, now: DateTime<Utc>) -> Option<ExchangeRatesDto> {
    if body.get("result").and_then(Value::as_str) != Some("success") {
        return None;
    }
    let rates = body.get("rates")?;
    let usd = rates.get("USD")?.as_f64()?;
    let cny = rates.get("CNY")?.as_f64()?;
    if !is_valid_rate(usd) || !is_valid_rate(cny) {
        return None;
    }
    let updated_at = body
        .get("time_last_update_unix")
        .and_then(Value::as_i64)
        .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0))
        .unwrap_or(now);
    Some(build_dto(usd, cny, "open.er-api.com", true, updated_at))
}

pub fn parse_frankfurter(body: &Value, now: DateTime<Utc>) -> Option<ExchangeRatesDto> {
    let rates = body.get("rates")?;
    let usd = rates.get("USD")?.as_f64()?;
    let cny = rates.get("CNY")?.as_f64()?;
    if !is_valid_rate(usd) || !is_valid_rate(cny) {
        return None;
    }
    Some(build_dto(usd, cny, "frankfurter.dev", true, now))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_open_er_api_response() {
        let now = Utc::now();
        let body = json!({
            "result": "success",
            "time_last_update_unix": 1798502551,
            "rates": { "USD": 0.029377, "CNY": 0.19633 }
        });
        let dto = parse_open_er_api(&body, now).expect("should parse primary payload");
        assert_eq!(dto.base, "THB");
        assert_eq!(dto.source, "open.er-api.com");
        assert!(dto.is_live);
        assert_eq!(dto.rates.get("THB"), Some(&1.0));
        assert!((dto.rates["USD"] - 0.029377).abs() < 1e-6);
        assert!((dto.thb_per_unit["USD"] - 34.0402).abs() < 0.01);
        assert!((dto.thb_per_unit["CNY"] - 5.0935).abs() < 0.01);
    }

    #[test]
    fn parses_frankfurter_response() {
        let now = Utc::now();
        let body = json!({
            "amount": 1.0,
            "base": "THB",
            "date": "2026-12-28",
            "rates": { "CNY": 0.19633, "USD": 0.029377 }
        });
        let dto = parse_frankfurter(&body, now).expect("should parse secondary payload");
        assert_eq!(dto.source, "frankfurter.dev");
        assert!(dto.is_live);
        assert!((dto.rates["CNY"] - 0.19633).abs() < 1e-6);
    }

    #[test]
    fn rejects_invalid_or_negative_rates() {
        let now = Utc::now();
        let bad_primary = json!({
            "result": "error",
            "rates": { "USD": 0.029, "CNY": 0.21 }
        });
        assert!(parse_open_er_api(&bad_primary, now).is_none());

        let neg_rate = json!({
            "rates": { "USD": -0.029, "CNY": 0.21 }
        });
        assert!(parse_frankfurter(&neg_rate, now).is_none());

        let zero_rate = json!({
            "rates": { "USD": 0.0, "CNY": 0.21 }
        });
        assert!(parse_frankfurter(&zero_rate, now).is_none());
    }
}
