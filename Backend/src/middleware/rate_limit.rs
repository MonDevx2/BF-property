use crate::error::AppError;
use crate::utils::jwt::hash_token;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_BUCKETS: usize = 20_000;
const PRUNE_THRESHOLD: usize = 2_000;

#[derive(Clone)]
pub struct RateLimiter {
    max_requests: u64,
    window: Duration,
    trust_proxy: bool,
    web_proxy_secret: Option<Arc<str>>,
    buckets: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
}

impl RateLimiter {
    pub fn new(max_requests: u64, window: Duration) -> Self {
        Self::with_proxy_trust(max_requests, window, false)
    }

    pub fn with_proxy_trust(max_requests: u64, window: Duration, trust_proxy: bool) -> Self {
        Self {
            max_requests,
            window,
            trust_proxy,
            web_proxy_secret: None,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Lets the Next.js server report each visitor's address, so web users do not share one quota.
    pub fn with_web_proxy_secret(mut self, secret: Option<&str>) -> Self {
        self.web_proxy_secret = secret.map(Arc::from);
        self
    }

    pub fn allow(&self, key: &str, now: Instant) -> bool {
        let mut map = match self.buckets.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };

        if map.len() > PRUNE_THRESHOLD {
            let win = self.window;
            map.retain(|_, q| {
                while let Some(&front) = q.front() {
                    if now.duration_since(front) >= win {
                        q.pop_front();
                    } else {
                        break;
                    }
                }
                !q.is_empty()
            });
            if map.len() >= MAX_BUCKETS {
                if let Some(evict_key) = map.keys().next().cloned() {
                    map.remove(&evict_key);
                }
            }
        }

        let queue = map.entry(key.to_string()).or_default();
        while let Some(&front) = queue.front() {
            if now.duration_since(front) >= self.window {
                queue.pop_front();
            } else {
                break;
            }
        }
        if (queue.len() as u64) >= self.max_requests {
            return false;
        }
        queue.push_back(now);
        true
    }
}

/// Checks the secret through its hash, so the comparison time says nothing about the value.
fn from_web_proxy(req: &Request, secret: Option<&str>) -> bool {
    let sent = req
        .headers()
        .get("x-bff-secret")
        .and_then(|v| v.to_str().ok());
    matches!((sent, secret), (Some(a), Some(b)) if hash_token(a) == hash_token(b))
}

fn extract_client_key(req: &Request, trust_proxy: bool, web_proxy_secret: Option<&str>) -> String {
    if from_web_proxy(req, web_proxy_secret) {
        if let Some(ip) = req
            .headers()
            .get("x-bff-client-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.trim().parse::<IpAddr>().ok())
        {
            return ip.to_string();
        }
    }
    if trust_proxy {
        // The last entry is the one our own proxy added. Earlier ones come from the caller.
        if let Some(ip) = req
            .headers()
            .get_all("x-forwarded-for")
            .iter()
            .next_back()
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.rsplit(',').next())
            .and_then(|s| s.trim().parse::<IpAddr>().ok())
        {
            return ip.to_string();
        }
    }
    if let Some(ConnectInfo(addr)) = req.extensions().get::<ConnectInfo<SocketAddr>>() {
        return addr.ip().to_string();
    }
    "local".to_string()
}

pub async fn rate_limit_middleware(
    State(limiter): State<RateLimiter>,
    req: Request,
    next: Next,
) -> Response {
    let key = extract_client_key(
        &req,
        limiter.trust_proxy,
        limiter.web_proxy_secret.as_deref(),
    );
    if !limiter.allow(&key, Instant::now()) {
        let mut resp = AppError::RateLimited("Too many requests, please slow down".to_string())
            .into_response();
        resp.headers_mut().insert(
            header::RETRY_AFTER,
            HeaderValue::from_str(&limiter.window.as_secs().max(1).to_string())
                .unwrap_or_else(|_| HeaderValue::from_static("60")),
        );
        return resp;
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(headers: &[(&str, &str)]) -> Request {
        let mut req = Request::builder().uri("/");
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        req.body(axum::body::Body::empty()).unwrap()
    }

    #[test]
    fn web_proxy_reports_the_visitor_only_with_the_right_secret() {
        let good = request(&[
            ("x-bff-secret", "s3cret"),
            ("x-bff-client-ip", "203.0.113.7"),
        ]);
        assert_eq!(
            extract_client_key(&good, false, Some("s3cret")),
            "203.0.113.7"
        );
        assert_eq!(extract_client_key(&good, false, None), "local");
        let bad = request(&[
            ("x-bff-secret", "guess"),
            ("x-bff-client-ip", "203.0.113.7"),
        ]);
        assert_eq!(extract_client_key(&bad, false, Some("s3cret")), "local");
    }

    #[test]
    fn trusted_proxy_ignores_addresses_the_caller_made_up() {
        let req = request(&[("x-forwarded-for", "1.1.1.1, 203.0.113.7")]);
        assert_eq!(extract_client_key(&req, true, None), "203.0.113.7");
        let junk = request(&[("x-forwarded-for", "not-an-ip")]);
        assert_eq!(extract_client_key(&junk, true, None), "local");
    }

    #[test]
    fn enforces_sliding_window_limit() {
        let limiter = RateLimiter::new(2, Duration::from_secs(60));
        let start = Instant::now();
        assert!(limiter.allow("ip-1", start));
        assert!(limiter.allow("ip-1", start + Duration::from_secs(10)));
        assert!(!limiter.allow("ip-1", start + Duration::from_secs(20)));
        assert!(limiter.allow("ip-2", start + Duration::from_secs(20)));
        assert!(limiter.allow("ip-1", start + Duration::from_secs(61)));
    }
}
