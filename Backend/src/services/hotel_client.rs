//! Talks to BFhotel through BF-API-GATEWAY. BFhotel keeps the rooms, the prices and the bookings.

use crate::config::Config;
use crate::dto::hotel::{CancelHotelBookingRequest, CreateHotelBookingRequest, HotelSearchQuery};
use crate::error::{AppError, AppResult};
use crate::models::hotel::{
    HotelCancellationQuote, HotelInfo, HotelOffer, HotelPromptPayQr, HotelReservation,
};
use chrono::{DateTime, SecondsFormat, Utc};
use reqwest::{Method, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

const TIMEOUT: Duration = Duration::from_secs(15);
const INFO_TTL: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct HotelClient {
    connection: Option<Arc<Connection>>,
}

struct Connection {
    http: reqwest::Client,
    base: String,
    key: String,
    info: RwLock<Option<(Instant, HotelInfo)>>,
}

impl HotelClient {
    pub fn from_config(config: &Config) -> Self {
        let connection = match (&config.bfhotel_api_url, &config.bfhotel_api_key) {
            (Some(url), Some(key)) => Some(Arc::new(Connection {
                http: reqwest::Client::builder()
                    .timeout(TIMEOUT)
                    .user_agent("BF-property-API/2.0")
                    .build()
                    .unwrap_or_default(),
                base: format!("{}/api/v1/partner", url.trim_end_matches('/')),
                key: key.clone(),
                info: RwLock::new(None),
            })),
            _ => None,
        };
        Self { connection }
    }

    pub fn is_enabled(&self) -> bool {
        self.connection.is_some()
    }

    /// The hotel, its terms and its rooms. Kept for a minute, because every visitor reads it.
    pub async fn info(&self) -> AppResult<HotelInfo> {
        let conn = self.connection()?;
        if let Some((at, info)) = conn.info.read().await.as_ref() {
            if at.elapsed() < INFO_TTL {
                return Ok(info.clone());
            }
        }
        let info: HotelInfo = call(conn.request(Method::GET, "/hotel")).await?;
        *conn.info.write().await = Some((Instant::now(), info.clone()));
        Ok(info)
    }

    pub async fn search(&self, q: &HotelSearchQuery) -> AppResult<Vec<HotelOffer>> {
        let req = self
            .connection()?
            .request(Method::GET, "/availability")
            .query(&[
                ("checkIn", q.check_in.to_string()),
                ("checkOut", q.check_out.to_string()),
                ("guests", q.guests.to_string()),
            ]);
        call(req).await
    }

    /// Safe to repeat: the hotel answers the same id with the same booking.
    pub async fn book(&self, r: &CreateHotelBookingRequest) -> AppResult<HotelReservation> {
        let body = json!({
            "partnerReference": r.id,
            "roomTypeId": r.room_type_id,
            "checkInDate": r.check_in_date,
            "checkOutDate": r.check_out_date,
            "adults": r.adults,
            "children": r.children,
            "firstName": r.first_name.trim(),
            "lastName": r.last_name.trim(),
            "email": r.email.trim(),
            "phone": r.phone.trim(),
            "specialRequests": r.special_requests.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            "expectedTotal": r.expected_total,
        });
        call(
            self.connection()?
                .request(Method::POST, "/reservations")
                .json(&body),
        )
        .await
    }

    /// Bookings from BF-property that changed at or after a time, oldest change first.
    pub async fn changes(&self, since: DateTime<Utc>) -> AppResult<Vec<HotelReservation>> {
        let since = since.to_rfc3339_opts(SecondsFormat::Micros, true);
        call(
            self.connection()?
                .request(Method::GET, "/reservations")
                .query(&[("updatedSince", since)]),
        )
        .await
    }

    pub async fn reservation(&self, code: &str) -> AppResult<HotelReservation> {
        call(
            self.connection()?
                .request(Method::GET, &reservation_path(code, "")),
        )
        .await
    }

    pub async fn promptpay_qr(&self, code: &str) -> AppResult<HotelPromptPayQr> {
        call(
            self.connection()?
                .request(Method::GET, &reservation_path(code, "/promptpay-qr")),
        )
        .await
    }

    /// `slip` is an image as a data URL.
    pub async fn send_slip(
        &self,
        code: &str,
        amount: f64,
        slip: &str,
    ) -> AppResult<HotelReservation> {
        call(
            self.connection()?
                .request(Method::POST, &reservation_path(code, "/slips"))
                .json(&json!({ "amount": amount, "slipData": slip })),
        )
        .await
    }

    pub async fn cancellation_quote(&self, code: &str) -> AppResult<HotelCancellationQuote> {
        call(
            self.connection()?
                .request(Method::GET, &reservation_path(code, "/cancellation-quote")),
        )
        .await
    }

    pub async fn cancel(
        &self,
        code: &str,
        r: &CancelHotelBookingRequest,
    ) -> AppResult<HotelReservation> {
        call(
            self.connection()?
                .request(Method::POST, &reservation_path(code, "/cancel"))
                .json(&json!({
                    "reason": r.reason,
                    "payoutDetails": r.payout_details,
                    "expectedRefund": r.expected_refund,
                })),
        )
        .await
    }

    fn connection(&self) -> AppResult<&Connection> {
        self.connection
            .as_deref()
            .ok_or_else(|| AppError::NotFound("Hotel booking is not available".to_string()))
    }
}

impl Connection {
    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.base))
            .header("X-Partner-Key", &self.key)
    }
}

/// The code comes from the hotel, but only letters, digits and dashes may enter a path.
fn reservation_path(code: &str, rest: &str) -> String {
    let safe: String = code
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    format!("/reservations/{safe}{rest}")
}

/// `Unavailable` means that nobody knows if the hotel acted on the request. Any other error is a clear no.
async fn call<T: DeserializeOwned>(req: RequestBuilder) -> AppResult<T> {
    let unavailable = || {
        AppError::Unavailable("The hotel is not answering right now, please try again".to_string())
    };
    let res = req.send().await.map_err(|e| {
        tracing::warn!(error = %e.without_url(), "BFhotel did not answer");
        unavailable()
    })?;
    let status = res.status();
    let body = res.bytes().await.map_err(|e| {
        tracing::warn!(error = %e.without_url(), "BFhotel's answer was cut off");
        unavailable()
    })?;
    let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);

    if status.is_success() {
        return serde_json::from_value(snake_keys(value)).map_err(|e| {
            tracing::error!(error = %e, "BFhotel answered in an unknown format");
            unavailable()
        });
    }
    let message = value["message"]
        .as_str()
        .unwrap_or("The hotel did not accept this request")
        .to_string();
    Err(match status {
        StatusCode::BAD_REQUEST
        | StatusCode::UNPROCESSABLE_ENTITY
        | StatusCode::PAYLOAD_TOO_LARGE => AppError::BadRequest(message),
        StatusCode::CONFLICT => AppError::Conflict(message),
        // BFhotel answers 404 to everything while its partner key is unset
        StatusCode::NOT_FOUND => AppError::NotFound(message),
        StatusCode::TOO_MANY_REQUESTS => AppError::RateLimited(message),
        _ => {
            tracing::error!(%status, %message, "BFhotel refused the call: check BFHOTEL_API_URL and BFHOTEL_API_KEY");
            unavailable()
        }
    })
}

/// BFhotel writes JSON keys as camelCase; this API uses snake_case.
fn snake_keys(value: Value) -> Value {
    match value {
        Value::Object(map) => map
            .into_iter()
            .map(|(k, v)| (snake(&k), snake_keys(v)))
            .collect(),
        Value::Array(items) => items.into_iter().map(snake_keys).collect(),
        other => other,
    }
}

fn snake(key: &str) -> String {
    let mut out = String::with_capacity(key.len() + 4);
    for c in key.chars() {
        if c.is_ascii_uppercase() {
            out.push('_');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renames_keys_but_not_values() {
        let got = snake_keys(json!({ "roomTypes": [{ "nameEn": "Sea View", "maxAdults": 2 }] }));
        assert_eq!(
            got,
            json!({ "room_types": [{ "name_en": "Sea View", "max_adults": 2 }] })
        );
    }

    #[test]
    fn a_code_cannot_leave_its_path() {
        assert_eq!(
            reservation_path("BF-1/../../users?x=", "/cancel"),
            "/reservations/BF-1usersx/cancel"
        );
    }
}
