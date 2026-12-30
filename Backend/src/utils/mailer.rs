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

    pub async fn send_email(&self, to: &str, subject: &str, body: &str) {
        let Some(host) = self.host.as_deref() else {
            tracing::info!(
                to = %to,
                subject = %subject,
                body = %body,
                "SMTP not configured; logged outbound email locally"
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
            .subject(subject)
            .body(body.to_string())
        {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!(error = %e, "Failed to build email message");
                return;
            }
        };

        let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
            .port(self.port);

        if let (Some(u), Some(p)) = (self.user.as_deref(), self.pass.as_deref()) {
            builder = builder.credentials(Credentials::new(u.to_string(), p.to_string()));
        }

        let transport = builder.build();
        if let Err(e) = transport.send(email).await {
            tracing::warn!(error = %e, host = %host, "Failed to dispatch SMTP email");
        }
    }
}
