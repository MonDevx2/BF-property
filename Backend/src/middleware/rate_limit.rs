use crate::error::AppError;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_BUCKETS: usize = 20_000;
const PRUNE_THRESHOLD: usize = 2_000;

#[derive(Clone)]
pub struct RateLimiter {
    max_requests: u64,
    window: Duration,
    trust_proxy: bool,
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
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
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

fn extract_client_key(req: &Request, trust_proxy: bool) -> String {
    if trust_proxy {
        if let Some(xff) = req
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 64)
        {
            return xff.to_string();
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
    let key = extract_client_key(&req, limiter.trust_proxy);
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
