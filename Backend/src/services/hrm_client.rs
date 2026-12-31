//! Calls BF-HRM through BF-API-GATEWAY. Without HRM_API_URL, staff sign in with a password kept here.

use crate::config::Config;
use crate::error::{AppError, AppResult};
use reqwest::{RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
pub struct Person {
    pub employee_id: Uuid,
    pub email: String,
    pub full_name: String,
    /// ADMIN or MODERATOR
    pub role: String,
    /// Goes up when the password changes or HR ends the person's sessions
    pub session_version: i32,
}

#[derive(Clone)]
pub struct HrmClient {
    http: reqwest::Client,
    /// The address and the service key
    connection: Option<(String, String)>,
}

impl HrmClient {
    pub fn from_config(config: &Config) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(8))
                .user_agent("BF-property-API/2.0")
                .build()
                .unwrap_or_default(),
            connection: config
                .hrm_api_url
                .as_deref()
                .map(|url| format!("{}/api/v1/apps/bfproperty", url.trim_end_matches('/')))
                .zip(config.hrm_service_key.clone()),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.connection.is_some()
    }

    /// Trades in the ticket that the browser brought back from BF-HRM. It works once.
    pub async fn redeem(&self, ticket: &str) -> AppResult<Person> {
        let (base, _) = self.connection()?;
        self.call(self.http.post(format!("{base}/redeem")).json(&json!({ "ticket": ticket })))
            .await
    }

    /// Everyone who may open the back office right now
    pub async fn people(&self) -> AppResult<Vec<Person>> {
        let (base, _) = self.connection()?;
        self.call(self.http.get(format!("{base}/people"))).await
    }

    fn connection(&self) -> AppResult<&(String, String)> {
        self.connection
            .as_ref()
            .ok_or_else(|| AppError::NotFound("BF-HRM is not connected".to_string()))
    }

    async fn call<T: DeserializeOwned>(&self, req: RequestBuilder) -> AppResult<T> {
        #[derive(Deserialize)]
        struct Answer<T> {
            data: T,
        }
        let down = |e: &dyn std::fmt::Display| {
            tracing::warn!(error = %e, "BF-HRM did not give a usable answer");
            AppError::Unavailable("BF-HRM cannot be reached. Please try again.".to_string())
        };
        let (_, key) = self.connection()?;
        let answer = req
            .header("X-Service-Key", key)
            .send()
            .await
            .map_err(|e| down(&e.without_url()))?;
        match answer.status() {
            StatusCode::OK => {}
            // Also the answer to a wrong service key, so the log helps when every sign-in fails
            StatusCode::UNAUTHORIZED => {
                tracing::warn!("BF-HRM refused a ticket. If this is every sign-in, check HRM_SERVICE_KEY.");
                return Err(AppError::Unauthorized("The sign-in took too long. Please try again.".to_string()));
            }
            status => return Err(down(&status)),
        }
        // A missing list must never read as "nobody has access"
        let body: Answer<T> = answer.json().await.map_err(|e| down(&e.without_url()))?;
        Ok(body.data)
    }
}
