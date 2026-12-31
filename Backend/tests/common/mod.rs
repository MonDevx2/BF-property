//! Shared by the newer test files. Each test file uses only a part of it.
#![allow(dead_code)]

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use bf_property_api::config::Config;
use bf_property_api::db::{create_pool, run_migrations};
use bf_property_api::services::chat_hub::ChatHub;
use bf_property_api::services::exchange_rate_service::ExchangeRateService;
use bf_property_api::utils::mailer::Mailer;
use bf_property_api::{build_router, AppState};
use hkdf::Hkdf;
use http_body_util::BodyExt;
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::{PublicKey, SecretKey};
use serde_json::{json, Value};
use sha2::Sha256;
use sqlx::PgPool;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tower::ServiceExt;
use uuid::Uuid;

pub struct App {
    pub router: axum::Router,
    pub pool: PgPool,
    pub config: Config,
    pub mailer: Mailer,
    pub outbox: Outbox,
}

pub async fn start(change: impl FnOnce(&mut Config)) -> App {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://bfproperty:bfproperty@localhost:5432/bfproperty_test".to_string()
    });
    let upload_dir = std::env::temp_dir().join(format!("bf-test-{}", Uuid::new_v4()));
    tokio::fs::create_dir_all(&upload_dir).await.unwrap();
    let pool = create_pool(&db_url).await.expect("connect test db");
    run_migrations(&pool).await.expect("run migrations");
    sqlx::query("TRUNCATE users, subscriptions, app_secrets, security_audit_logs RESTART IDENTITY CASCADE")
        .execute(&pool)
        .await
        .expect("truncate tables");

    let outbox = Outbox::open().await;
    let mut config = Config::for_test(db_url, upload_dir);
    config.smtp_host = Some("127.0.0.1".into());
    config.smtp_port = outbox.port;
    change(&mut config);
    let mailer = Mailer::from_config(&config);
    let state = AppState {
        pool: pool.clone(),
        mailer: mailer.clone(),
        exchange_rates: ExchangeRateService::new(),
        chat_hub: ChatHub::new(),
        config: config.clone(),
    };
    App { router: build_router(state), pool, config, mailer, outbox }
}

pub struct Account {
    pub token: String,
    pub id: Uuid,
    pub email: String,
}

impl App {
    pub async fn req(
        &self,
        method: &str,
        uri: &str,
        who: Option<&Account>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(format!("/api/v1{uri}"));
        if let Some(a) = who {
            builder = builder.header("Authorization", format!("Bearer {}", a.token));
        }
        let payload = match body {
            Some(v) => {
                builder = builder.header("Content-Type", "application/json");
                Body::from(v.to_string())
            }
            None => Body::empty(),
        };
        let resp = self.router.clone().oneshot(builder.body(payload).unwrap()).await.unwrap();
        let status = resp.status();
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    /// Registers an account with a verified email and gives it a role.
    pub async fn account(&self, name: &str, role: &str) -> Account {
        let email = format!("{name}@v29.test");
        let (st, v) = self
            .req(
                "POST",
                "/auth/register",
                None,
                Some(json!({ "email": email, "password": "Password123!", "display_name": name })),
            )
            .await;
        assert_eq!(st, StatusCode::CREATED, "{v}");
        let id: Uuid = v["data"]["user"]["id"].as_str().unwrap().parse().unwrap();
        sqlx::query("UPDATE users SET role = $1, email_verified_at = NOW(), is_verified_agent = $1 = 'agent' WHERE id = $2")
            .bind(role)
            .bind(id)
            .execute(&self.pool)
            .await
            .unwrap();
        Account { token: v["data"]["access_token"].as_str().unwrap().to_string(), id, email }
    }

    pub async fn listing(&self, who: &Account, name: &str, price: i64) -> Value {
        let (st, v) = self
            .req(
                "POST",
                "/properties",
                Some(who),
                Some(json!({
                    "name": name, "property_type": 3, "listing_intent": "sale", "status": 1,
                    "price": price, "property_size": 50.0, "bedrooms": 1, "bathrooms": 1,
                    "province": "กรุงเทพมหานคร"
                })),
            )
            .await;
        assert_eq!(st, StatusCode::CREATED, "{v}");
        v["data"].clone()
    }

    pub async fn room(&self, buyer: &Account, listing: &Value) -> String {
        let (st, v) = self
            .req("POST", "/chat/rooms", Some(buyer), Some(json!({ "property_id": listing["id"] })))
            .await;
        assert_eq!(st, StatusCode::OK, "{v}");
        v["data"]["id"].as_str().unwrap().to_string()
    }

    pub async fn say(&self, who: &Account, room: &str, text: &str) {
        let (st, v) = self
            .req("POST", &format!("/chat/rooms/{room}/messages"), Some(who), Some(json!({ "body": text })))
            .await;
        assert_eq!(st, StatusCode::CREATED, "{v}");
    }
}

/// A mail server that keeps what it gets
#[derive(Clone)]
pub struct Outbox {
    pub port: u16,
    mails: Arc<Mutex<Vec<Mail>>>,
}

#[derive(Clone, Debug)]
pub struct Mail {
    pub to: String,
    pub subject: String,
    pub text: String,
}

impl Outbox {
    async fn open() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let outbox = Self {
            port: listener.local_addr().unwrap().port(),
            mails: Arc::default(),
        };
        let mails = outbox.mails.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let mails = mails.clone();
                tokio::spawn(async move {
                    let (read, mut write) = socket.into_split();
                    let mut lines = BufReader::new(read).lines();
                    let _ = write.write_all(b"220 test\r\n").await;
                    let (mut to, mut raw, mut in_data) = (String::new(), String::new(), false);
                    while let Ok(Some(line)) = lines.next_line().await {
                        if in_data {
                            if line == "." {
                                in_data = false;
                                mails.lock().unwrap().push(Mail::read(&to, &raw));
                                raw.clear();
                                let _ = write.write_all(b"250 ok\r\n").await;
                            } else {
                                raw.push_str(&line);
                                raw.push('\n');
                            }
                            continue;
                        }
                        let answer: &[u8] = match line.get(..4).unwrap_or_default() {
                            "EHLO" => b"250 test\r\n",
                            "RCPT" => {
                                to = line.split(['<', '>']).nth(1).unwrap().to_string();
                                b"250 ok\r\n"
                            }
                            "DATA" => {
                                in_data = true;
                                b"354 go on\r\n"
                            }
                            "QUIT" => b"221 bye\r\n",
                            _ => b"250 ok\r\n",
                        };
                        let _ = write.write_all(answer).await;
                    }
                });
            }
        });
        outbox
    }

    /// Mails go out after the request was answered, so this waits for the number that should come.
    pub async fn wait_for(&self, count: usize) -> Vec<Mail> {
        for _ in 0..100 {
            if self.mails.lock().unwrap().len() >= count {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let mails = self.mails.lock().unwrap().clone();
        assert_eq!(mails.len(), count, "{mails:#?}");
        mails
    }

    pub async fn to(&self, email: &str, count: usize) -> Vec<Mail> {
        for _ in 0..100 {
            if self.mails.lock().unwrap().iter().filter(|m| m.to == email).count() >= count {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let all = self.mails.lock().unwrap().clone();
        let mine: Vec<Mail> = all.iter().filter(|m| m.to == email).cloned().collect();
        assert_eq!(mine.len(), count, "{all:#?}");
        mine
    }

    pub fn clear(&self) {
        self.mails.lock().unwrap().clear();
    }
}

impl Mail {
    fn read(to: &str, raw: &str) -> Self {
        let (head, body) = raw.split_once("\n\n").unwrap();
        let head = head.replace("\n ", " ");
        let subject = head.lines().find_map(|l| l.strip_prefix("Subject: ")).unwrap();
        // Spaces between two encoded words do not count, all others do
        let (mut read, mut was_encoded) = (String::new(), false);
        for (i, word) in subject.split(' ').enumerate() {
            let encoded = word.strip_prefix("=?utf-8?b?").and_then(|w| w.strip_suffix("?="));
            if i > 0 && !(was_encoded && encoded.is_some()) {
                read.push(' ');
            }
            match encoded {
                Some(w) => {
                    let bytes = base64::engine::general_purpose::STANDARD.decode(w).unwrap();
                    read.push_str(std::str::from_utf8(&bytes).unwrap());
                }
                None => read.push_str(word),
            }
            was_encoded = encoded.is_some();
        }
        let subject = read;
        // The first part is the plain text
        let part = body.split("\n--").next().unwrap();
        let (part_head, part) = part.split_once("\n\n").unwrap();
        let text = if part_head.contains("base64") {
            let raw: String = part.split_whitespace().collect();
            String::from_utf8(base64::engine::general_purpose::STANDARD.decode(raw).unwrap()).unwrap()
        } else {
            part.replace("=\n", "").replace("=3D", "=")
        };
        Self { to: to.to_string(), subject: subject.trim().to_string(), text: text.replace("\r\n", "\n") }
    }
}

/// A browser that signed up for push, with the keys to read what comes
pub struct Browser {
    secret: SecretKey,
    auth: [u8; 16],
}

impl Browser {
    pub fn new() -> Self {
        Self { secret: SecretKey::random(&mut rand::rngs::OsRng), auth: *b"sixteen bytes ok" }
    }

    fn public(&self) -> Vec<u8> {
        self.secret.public_key().to_encoded_point(false).as_bytes().to_vec()
    }

    pub fn registration(&self, endpoint: &str) -> Value {
        json!({
            "platform": "web", "endpoint_or_token": endpoint,
            "p256dh": URL_SAFE_NO_PAD.encode(self.public()),
            "auth_secret": URL_SAFE_NO_PAD.encode(self.auth),
        })
    }

    pub fn read(&self, body: &[u8]) -> Value {
        let (salt, server) = (&body[..16], &body[21..86]);
        let theirs = PublicKey::from_sec1_bytes(server).unwrap();
        let shared = p256::ecdh::diffie_hellman(self.secret.to_nonzero_scalar(), theirs.as_affine());
        let mut info = b"WebPush: info\0".to_vec();
        info.extend(self.public());
        info.extend(server);
        let mut ikm = [0u8; 32];
        Hkdf::<Sha256>::new(Some(&self.auth), shared.raw_secret_bytes()).expand(&info, &mut ikm).unwrap();
        let keys = Hkdf::<Sha256>::new(Some(salt), &ikm);
        let (mut key, mut nonce) = ([0u8; 16], [0u8; 12]);
        keys.expand(b"Content-Encoding: aes128gcm\0", &mut key).unwrap();
        keys.expand(b"Content-Encoding: nonce\0", &mut nonce).unwrap();
        let mut plain = Aes128Gcm::new_from_slice(&key)
            .unwrap()
            .decrypt(Nonce::from_slice(&nonce), &body[86..])
            .unwrap();
        assert_eq!(plain.pop(), Some(2));
        serde_json::from_slice(&plain).unwrap()
    }
}
