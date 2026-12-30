use crate::config::Config;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

#[derive(Clone)]
pub struct Mailer {
    host: Option<String>,
    port: u16,
    user: Option<String>,
    pass: Option<String>,
    from: String,
}

fn sanitize_header_value(raw: &str) -> String {
    raw.replace(['\r', '\n'], " ").trim().to_string()
}

fn is_local_dev_smtp(host: &str, port: u16) -> bool {
    let h = host.trim().to_ascii_lowercase();
    matches!(
        h.as_str(),
        "localhost" | "127.0.0.1" | "::1" | "mailpit" | "mailhog"
    ) || port == 1025
}

impl Mailer {
    pub fn from_config(config: &Config) -> Self {
        Self {
            host: config.smtp_host.clone(),
            port: config.smtp_port,
            user: config.smtp_user.clone(),
            pass: config.smtp_pass.clone(),
            from: config.smtp_from.clone(),
        }
    }

    pub fn is_configured(&self) -> bool {
        self.host
            .as_deref()
            .map(|h| !h.trim().is_empty())
            .unwrap_or(false)
    }

    pub async fn send_email(&self, to: &str, subject: &str, body: &str) {
        let safe_subject = sanitize_header_value(subject);
        let Some(host) = self.host.as_deref() else {
            // Do not log email bodies to avoid leaking reset/verification tokens into logs.
            tracing::info!(
                to = %to,
                subject = %safe_subject,
                "SMTP not configured; outbound email suppressed"
            );
            return;
        };

        let from_addr = match self.from.parse() {
            Ok(a) => a,
            Err(e) => {
                tracing::warn!(error = %e, "Invalid SMTP_FROM address");
                return;
            }
        };
        let to_addr = match to.parse() {
            Ok(a) => a,
            Err(e) => {
                tracing::warn!(error = %e, to = %to, "Invalid recipient email address");
                return;
            }
        };

        let email = match Message::builder()
            .from(from_addr)
            .to(to_addr)
            .subject(safe_subject)
            .body(body.to_string())
        {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!(error = %e, "Failed to build email message");
                return;
            }
        };

        let mut builder = if is_local_dev_smtp(host, self.port) {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host).port(self.port)
        } else {
            match AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host) {
                Ok(b) => b.port(self.port),
                Err(e) => {
                    tracing::warn!(error = %e, host = %host, "Failed to initialize STARTTLS SMTP relay");
                    return;
                }
            }
        };

        if let (Some(u), Some(p)) = (self.user.as_deref(), self.pass.as_deref()) {
            builder = builder.credentials(Credentials::new(u.to_string(), p.to_string()));
        }

        let transport = builder.build();
        if let Err(e) = transport.send(email).await {
            tracing::warn!(error = %e, host = %host, "Failed to dispatch SMTP email");
        }
    }
}
