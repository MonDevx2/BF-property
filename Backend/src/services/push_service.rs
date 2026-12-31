//! Sends new notifications on to people's browsers and phones, and a mail to those who have
//! neither when a chat message stays unread.

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::services::notice::Lang;
use crate::utils::fcm::{Fcm, Sent};
use crate::utils::mailer::{Letter, Mailer};
use crate::utils::web_push::{self, VapidKey};
use chrono::Utc;
use futures_util::StreamExt;
use reqwest::Url;
use serde::Serialize;
use serde_json::json;
use sqlx::postgres::PgListener;
use sqlx::PgPool;
use std::time::Duration;
use utoipa::ToSchema;
use uuid::Uuid;

/// The push services of Chrome, Edge, Firefox and Safari. An address anywhere else is refused,
/// so nobody can make this server call a machine of their choice.
const PUSH_HOSTS: &[&str] = &[
    "fcm.googleapis.com",
    "android.googleapis.com",
    "push.services.mozilla.com",
    "notify.windows.com",
    "push.apple.com",
];
const PARALLEL_PUSHES: usize = 8;
const UNREAD_CHAT_MINUTES: i32 = 10;

pub fn is_push_service(endpoint: &str, test_host: Option<&str>) -> bool {
    let Ok(url) = Url::parse(endpoint) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    if let Some(test) = test_host {
        return format!("{host}:{}", url.port().unwrap_or(0)) == test;
    }
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && PUSH_HOSTS
            .iter()
            .any(|h| host == *h || host.strip_suffix(h).is_some_and(|rest| rest.ends_with('.')))
}

/// What a browser or the app needs to know before it offers push alerts
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PushConfig {
    /// The server's public key, for PushManager.subscribe in the browser
    pub web_public_key: String,
    /// Whether this server can reach the Android and iOS apps
    pub mobile: bool,
}

pub async fn push_config(pool: &PgPool, config: &Config) -> AppResult<PushConfig> {
    Ok(PushConfig {
        web_public_key: vapid_key(pool).await?.public(),
        mobile: config.fcm_service_account_file.is_some(),
    })
}

/// The server makes its key once and keeps it, because every browser's address is tied to it.
async fn vapid_key(pool: &PgPool) -> AppResult<VapidKey> {
    const NAME: &str = "vapid_private_key";
    const READ: &str = "SELECT value FROM app_secrets WHERE name = $1";
    let mut saved: Option<String> = sqlx::query_scalar(READ).bind(NAME).fetch_optional(pool).await?;
    if saved.is_none() {
        sqlx::query("INSERT INTO app_secrets (name, value) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(NAME)
            .bind(VapidKey::generate().private())
            .execute(pool)
            .await?;
        // Another server may have been faster, so read what is there now
        saved = sqlx::query_scalar(READ).bind(NAME).fetch_optional(pool).await?;
    }
    saved
        .and_then(|raw| VapidKey::parse(&raw))
        .ok_or_else(|| AppError::Internal("The push key in app_secrets is damaged".to_string()))
}

#[derive(Clone)]
pub struct Pusher {
    pool: PgPool,
    http: reqwest::Client,
    vapid: VapidKey,
    fcm: Option<Fcm>,
    contact: String,
    test_host: Option<String>,
}

#[derive(sqlx::FromRow)]
struct Job {
    device_id: Uuid,
    platform: String,
    address: String,
    p256dh: Option<String>,
    auth_secret: Option<String>,
    kind: String,
    title: String,
    body: String,
    link: Option<String>,
}

impl Pusher {
    pub async fn new(pool: PgPool, config: &Config) -> AppResult<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let fcm = match &config.fcm_service_account_file {
            Some(path) => Some(Fcm::from_file(path, http.clone()).map_err(AppError::Internal)?),
            None => None,
        };
        Ok(Self {
            vapid: vapid_key(&pool).await?,
            contact: config.web_base_url.clone(),
            test_host: config.push_test_host.clone(),
            pool,
            http,
            fcm,
        })
    }

    /// Sends what is waiting. Returns how many notifications it took, sent or not.
    pub async fn deliver_waiting(&self) -> AppResult<u64> {
        // Taken first, so two servers never send the same one twice. An alert older than an hour
        // would only confuse, so after a long stop those are skipped.
        let taken: Vec<Uuid> = sqlx::query_scalar(
            r#"
            UPDATE notifications SET push_pending = FALSE
            WHERE id IN (
                SELECT id FROM notifications WHERE push_pending
                ORDER BY created_at LIMIT 100 FOR UPDATE SKIP LOCKED
            )
            RETURNING id
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        if taken.is_empty() {
            return Ok(0);
        }
        let jobs: Vec<Job> = sqlx::query_as(
            r#"
            SELECT d.id AS device_id, d.platform, d.endpoint_or_token AS address, d.p256dh,
                   d.auth_secret, n.kind, n.title, n.body, n.link
            FROM notifications n
            JOIN push_subscriptions d ON d.user_id = n.user_id AND d.enabled
            WHERE n.id = ANY($1) AND n.created_at > NOW() - INTERVAL '1 hour'
            "#,
        )
        .bind(&taken)
        .fetch_all(&self.pool)
        .await?;
        futures_util::stream::iter(jobs)
            .for_each_concurrent(PARALLEL_PUSHES, |job| async move {
                if self.push(&job).await == Sent::Gone {
                    let _ = sqlx::query("DELETE FROM push_subscriptions WHERE id = $1")
                        .bind(job.device_id)
                        .execute(&self.pool)
                        .await;
                }
            })
            .await;
        Ok(taken.len() as u64)
    }

    async fn push(&self, job: &Job) -> Sent {
        let body: String = job.body.chars().take(300).collect();
        let link = job.link.as_deref().unwrap_or("/notifications");
        if job.platform != "web" {
            return match &self.fcm {
                Some(fcm) => fcm.send(&job.address, &job.title, &body, link).await,
                None => Sent::Failed,
            };
        }
        if !is_push_service(&job.address, self.test_host.as_deref()) {
            return Sent::Gone;
        }
        let (Some(p256dh), Some(auth), Ok(url)) =
            (&job.p256dh, &job.auth_secret, Url::parse(&job.address))
        else {
            return Sent::Gone;
        };
        let message = json!({ "title": job.title, "body": body, "link": link, "kind": job.kind });
        let Some(sealed) = web_push::encrypt(p256dh, auth, message.to_string().as_bytes()) else {
            return Sent::Gone;
        };
        let audience = url.origin().ascii_serialization();
        let authorization =
            self.vapid
                .authorization(&audience, &self.contact, Utc::now().timestamp() + 12 * 3600);
        let answer = self
            .http
            .post(url)
            .header("Authorization", authorization)
            .header("Content-Encoding", "aes128gcm")
            .header("TTL", "86400")
            .header("Urgency", "high")
            .body(sealed)
            .send()
            .await;
        match answer {
            Ok(r) if r.status().is_success() => Sent::Ok,
            Ok(r) if matches!(r.status().as_u16(), 404 | 410) => Sent::Gone,
            Ok(r) => {
                tracing::warn!(status = %r.status(), service = %audience, "A push alert was refused");
                Sent::Failed
            }
            Err(e) => {
                tracing::warn!(error = %e.without_url(), service = %audience, "Could not send a push alert");
                Sent::Failed
            }
        }
    }
}

/// People without push still hear about a chat: one mail for each run of unread messages.
pub async fn mail_unread_chats(pool: &PgPool, mailer: &Mailer) -> AppResult<usize> {
    if !mailer.is_configured() {
        return Ok(0);
    }
    let waiting: Vec<(Uuid, Uuid, String, String, String, i64)> = sqlx::query_as(
        r#"
        WITH waiting AS (
            SELECT r.id AS room_id, u.id AS user_id, u.email, u.locale, s.display_name AS sender,
                   COUNT(*) AS messages, MIN(m.created_at) AS oldest
            FROM chat_messages m
            JOIN chat_rooms r ON r.id = m.room_id
            JOIN users s ON s.id = m.sender_id
            JOIN users u ON u.id = CASE WHEN m.sender_id = r.buyer_id THEN r.seller_id ELSE r.buyer_id END
            WHERE m.read_at IS NULL AND u.deleted_at IS NULL
              AND m.created_at BETWEEN NOW() - INTERVAL '1 day' AND NOW() - make_interval(mins => $1)
              AND NOT EXISTS (SELECT 1 FROM push_subscriptions p WHERE p.user_id = u.id AND p.enabled)
            GROUP BY r.id, u.id, s.id
        ), told AS (
            INSERT INTO chat_unread_mails AS c (room_id, user_id)
            SELECT room_id, user_id FROM waiting w
            ON CONFLICT (room_id, user_id) DO UPDATE SET sent_at = NOW()
                WHERE c.sent_at < (SELECT oldest FROM waiting w
                                   WHERE w.room_id = c.room_id AND w.user_id = c.user_id)
            RETURNING room_id, user_id
        )
        SELECT w.room_id, w.user_id, w.email, w.locale, w.sender, w.messages
        FROM waiting w JOIN told t USING (room_id, user_id)
        "#,
    )
    .bind(UNREAD_CHAT_MINUTES)
    .fetch_all(pool)
    .await?;

    for (room_id, _, email, locale, sender, messages) in &waiting {
        let lang = Lang::of(locale);
        mailer.send_soon(
            email,
            Letter {
                subject: match lang {
                    Lang::Th => format!("BF-property: {sender} ส่งข้อความถึงคุณ"),
                    Lang::En => format!("BF-property: {sender} sent you a message"),
                },
                paragraphs: vec![match lang {
                    Lang::Th => format!("คุณมีข้อความที่ยังไม่ได้อ่าน {messages} ข้อความจาก {sender}"),
                    Lang::En => format!("Unread messages from {sender}: {messages}"),
                }],
                button: Some((
                    lang.pick("เปิดแชท", "Open the chat").to_string(),
                    format!("/chat?room={room_id}"),
                )),
                small_print: Some(
                    lang.pick(
                        "เปิดแจ้งเตือนในหน้าแชท แล้วระบบจะแจ้งที่เครื่องแทนอีเมลนี้",
                        "Turn on alerts on the chat page to hear on your device instead of by mail.",
                    )
                    .to_string(),
                ),
                ..Letter::default()
            },
        );
    }
    Ok(waiting.len())
}

/// Runs for as long as the server does. New notifications wake it through the database.
pub fn start(pool: PgPool, config: &Config, mailer: Mailer) {
    let config = config.clone();
    tokio::spawn(async move {
        let pusher = loop {
            match Pusher::new(pool.clone(), &config).await {
                Ok(p) => break p,
                Err(e) => {
                    tracing::error!(error = %e, "Push alerts are off, trying again in a minute");
                    tokio::time::sleep(Duration::from_secs(60)).await;
                }
            }
        };
        let mut last_mails = std::time::Instant::now();
        loop {
            let mut listener = match PgListener::connect_with(&pool).await {
                Ok(l) => l,
                Err(e) => {
                    tracing::warn!(error = %e, "Push worker lost the database");
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    continue;
                }
            };
            if listener.listen("bf_push").await.is_err() {
                continue;
            }
            loop {
                match pusher.deliver_waiting().await {
                    Ok(0) => {}
                    Ok(_) => continue,
                    Err(e) => tracing::warn!(error = %e, "Could not read waiting push alerts"),
                }
                if last_mails.elapsed() >= Duration::from_secs(60) {
                    last_mails = std::time::Instant::now();
                    if let Err(e) = mail_unread_chats(&pool, &mailer).await {
                        tracing::warn!(error = %e, "Could not mail about unread chats");
                    }
                }
                // Looks again by itself too, in case a wake-up got lost
                if let Ok(Err(_)) =
                    tokio::time::timeout(Duration::from_secs(30), listener.recv()).await
                {
                    break;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_push_services_are_called() {
        for good in [
            "https://fcm.googleapis.com/fcm/send/abc:123",
            "https://updates.push.services.mozilla.com/wpush/v2/gAAAA",
            "https://wns2-par02p.notify.windows.com/w/?token=abc",
            "https://web.push.apple.com/QGv",
        ] {
            assert!(is_push_service(good, None), "{good}");
        }
        for bad in [
            "http://fcm.googleapis.com/fcm/send/abc",
            "https://fcm.googleapis.com:8443/fcm/send/abc",
            "https://evilfcm.googleapis.com.example/x",
            "https://notfcm.googleapis.com/x",
            "https://127.0.0.1/x",
            "https://api:8080/x",
            "https://user:pw@web.push.apple.com/x",
            "nonsense",
        ] {
            assert!(!is_push_service(bad, None), "{bad}");
        }
    }
}
