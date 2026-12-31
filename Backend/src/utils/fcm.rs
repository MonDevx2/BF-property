//! Push alerts for the Android and iOS apps, through Firebase Cloud Messaging (HTTP v1).

use chrono::Utc;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

const SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";

#[derive(Deserialize)]
struct ServiceAccount {
    project_id: String,
    client_email: String,
    private_key: String,
    token_uri: String,
}

/// What became of one message
#[derive(Debug, PartialEq, Eq)]
pub enum Sent {
    Ok,
    /// The app was removed, or it has another address now
    Gone,
    Failed,
}

#[derive(Clone)]
pub struct Fcm {
    account: Arc<ServiceAccount>,
    key: EncodingKey,
    http: reqwest::Client,
    /// The access token and when it has to be asked for again
    token: Arc<Mutex<Option<(String, i64)>>>,
    send_url: String,
}

impl Fcm {
    pub fn from_file(path: &Path, http: reqwest::Client) -> Result<Self, String> {
        let raw = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let account: ServiceAccount =
            serde_json::from_slice(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
        let key = EncodingKey::from_rsa_pem(account.private_key.as_bytes())
            .map_err(|e| format!("{}: private_key: {e}", path.display()))?;
        let send_url = format!(
            "https://fcm.googleapis.com/v1/projects/{}/messages:send",
            account.project_id
        );
        Ok(Self {
            account: Arc::new(account),
            key,
            http,
            token: Arc::default(),
            send_url,
        })
    }

    async fn access_token(&self) -> Option<String> {
        let now = Utc::now().timestamp();
        let mut saved = self.token.lock().await;
        if let Some((token, until)) = saved.as_ref() {
            if *until > now {
                return Some(token.clone());
            }
        }
        let claims = json!({
            "iss": self.account.client_email,
            "scope": SCOPE,
            "aud": self.account.token_uri,
            "iat": now,
            "exp": now + 3600,
        });
        let assertion = encode(&Header::new(Algorithm::RS256), &claims, &self.key).ok()?;

        #[derive(Deserialize)]
        struct Answer {
            access_token: String,
            expires_in: i64,
        }
        let answer = self
            .http
            .post(&self.account.token_uri)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
                ("assertion", assertion.as_str()),
            ])
            .send()
            .await
            .and_then(|r| r.error_for_status());
        let answer: Answer = match answer {
            Ok(r) => r.json().await.ok()?,
            Err(e) => {
                tracing::warn!(error = %e.without_url(), "Firebase gave no access token");
                return None;
            }
        };
        *saved = Some((answer.access_token.clone(), now + answer.expires_in - 120));
        Some(answer.access_token)
    }

    pub async fn send(&self, device: &str, title: &str, body: &str, link: &str) -> Sent {
        let Some(token) = self.access_token().await else {
            return Sent::Failed;
        };
        let message = json!({ "message": {
            "token": device,
            "notification": { "title": title, "body": body },
            "data": { "link": link },
            "android": { "priority": "high", "notification": { "channel_id": "bf_alerts" } },
            "apns": { "payload": { "aps": { "sound": "default" } } },
        }});
        let answer = self
            .http
            .post(&self.send_url)
            .bearer_auth(token)
            .json(&message)
            .send()
            .await;
        match answer {
            Ok(r) if r.status().is_success() => Sent::Ok,
            Ok(r) => {
                let status = r.status();
                let text = r.text().await.unwrap_or_default();
                if status.as_u16() == 404 || text.contains("UNREGISTERED") {
                    return Sent::Gone;
                }
                tracing::warn!(%status, "Firebase refused a push alert");
                Sent::Failed
            }
            Err(e) => {
                tracing::warn!(error = %e.without_url(), "Could not reach Firebase");
                Sent::Failed
            }
        }
    }
}
