use crate::config::Config;
use crate::services::account_service::is_deleted_address;
use crate::services::notice::{Lang, Notice};
use lettre::transport::smtp::authentication::Credentials;
use lettre::message::MultiPart;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use std::sync::Arc;
use tokio::sync::Semaphore;

/// Mails that go out at the same time. More would make a provider think of spam.
const PARALLEL_MAILS: usize = 4;

/// One mail, before it becomes text and HTML
#[derive(Clone, Default)]
pub struct Letter {
    pub subject: String,
    pub paragraphs: Vec<String>,
    /// A label, and a path on the web app
    pub button: Option<(String, String)>,
    pub small_print: Option<String>,
    /// A path that stops this kind of mail. Mail apps show it as their own button.
    pub unsubscribe: Option<String>,
}

#[derive(Clone)]
pub struct Mailer {
    web: String,
    turns: Arc<Semaphore>,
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
            web: config.web_base_url.clone(),
            turns: Arc::new(Semaphore::new(PARALLEL_MAILS)),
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

    /// A full address of a page on the web app
    pub fn link(&self, path: &str) -> String {
        format!("{}{path}", self.web)
    }

    /// Tells someone by mail what the app tells them inside
    pub fn send_notice(&self, to: &str, lang: Lang, notice: &Notice<'_>) {
        self.send_soon(
            to,
            Letter {
                subject: format!("BF-property: {}", notice.title(lang)),
                paragraphs: vec![notice.body(lang)],
                button: Some((notice.action(lang).to_string(), notice.link())),
                ..Letter::default()
            },
        );
    }

    /// Sends without making the caller wait. A slow mail server must not slow down a page.
    pub fn send_soon(&self, to: &str, letter: Letter) {
        if is_deleted_address(to) {
            return;
        }
        let (mailer, to) = (self.clone(), to.to_string());
        tokio::spawn(async move {
            let turn = mailer.turns.clone().acquire_owned().await;
            mailer.send(&to, &letter).await;
            drop(turn);
        });
    }

    /// Returns whether the mail server took it.
    pub async fn send(&self, to: &str, letter: &Letter) -> bool {
        let subject = sanitize_header_value(&letter.subject);
        let Some(host) = self.host.as_deref() else {
            // Do not log email bodies to avoid leaking reset/verification tokens into logs.
            tracing::info!(subject = %subject, "SMTP not configured; outbound email suppressed");
            return false;
        };
        match self.dispatch(host, to, &subject, letter).await {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!(error = %e, host = %host, subject = %subject, "Could not send an email");
                false
            }
        }
    }

    async fn dispatch(
        &self,
        host: &str,
        to: &str,
        subject: &str,
        letter: &Letter,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut message = Message::builder()
            .from(self.from.parse()?)
            .to(to.parse()?)
            .subject(subject);
        if let Some(path) = &letter.unsubscribe {
            message = message.header(ListUnsubscribe(format!("<{}>", self.link(path))));
        }
        let message = message.multipart(MultiPart::alternative_plain_html(
            self.as_text(letter),
            self.as_html(letter),
        ))?;

        let builder = if is_local_dev_smtp(host, self.port) {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
        } else if self.port == 465 {
            // The one port that speaks TLS from the first byte
            AsyncSmtpTransport::<Tokio1Executor>::relay(host)?
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)?
        };
        let mut builder = builder.port(self.port);
        if let (Some(u), Some(p)) = (self.user.as_deref(), self.pass.as_deref()) {
            builder = builder.credentials(Credentials::new(u.to_string(), p.to_string()));
        }
        builder.build().send(message).await?;
        Ok(())
    }

    fn as_text(&self, letter: &Letter) -> String {
        let mut text = letter.paragraphs.join("\n\n");
        if let Some((label, path)) = &letter.button {
            text.push_str(&format!("\n\n{label}:\n{}", self.link(path)));
        }
        if let Some(small) = &letter.small_print {
            text.push_str(&format!("\n\n{small}"));
        }
        if let Some(path) = &letter.unsubscribe {
            text.push_str(&format!("\n{}", self.link(path)));
        }
        text.push_str("\n\nBF-property\n");
        text
    }

    fn as_html(&self, letter: &Letter) -> String {
        let paragraphs: String = letter
            .paragraphs
            .iter()
            .map(|p| {
                format!(
                    "<p style=\"margin:0 0 16px;line-height:1.6\">{}</p>",
                    escape_html(p).replace('\n', "<br>")
                )
            })
            .collect();
        let button = letter
            .button
            .as_ref()
            .map(|(label, path)| {
                format!(
                    "<p style=\"margin:24px 0\"><a href=\"{}\" style=\"background:#14428a;color:#ffffff;padding:12px 22px;border-radius:8px;text-decoration:none;font-weight:bold;display:inline-block\">{}</a></p>",
                    escape_html(&self.link(path)),
                    escape_html(label)
                )
            })
            .unwrap_or_default();
        let mut small = letter
            .small_print
            .as_deref()
            .map(escape_html)
            .unwrap_or_default();
        if let Some(path) = &letter.unsubscribe {
            let address = escape_html(&self.link(path));
            small.push_str(&format!("<br><a href=\"{address}\" style=\"color:#475569\">{address}</a>"));
        }
        format!(
            "<!doctype html><html><body style=\"margin:0;padding:24px;background:#f1f5f9;font-family:sans-serif;color:#0f172a;font-size:16px\">\
             <div style=\"max-width:560px;margin:0 auto;background:#ffffff;border-radius:12px;padding:28px\">\
             <p style=\"margin:0 0 20px;font-weight:bold;color:#14428a\">BF-property</p>{paragraphs}{button}\
             <p style=\"margin:24px 0 0;font-size:13px;line-height:1.5;color:#475569\">{small}</p></div></body></html>"
        )
    }
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[derive(Clone)]
struct ListUnsubscribe(String);

impl lettre::message::header::Header for ListUnsubscribe {
    fn name() -> lettre::message::header::HeaderName {
        lettre::message::header::HeaderName::new_from_ascii_str("List-Unsubscribe")
    }
    fn parse(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Self(s.to_string()))
    }
    fn display(&self) -> lettre::message::header::HeaderValue {
        lettre::message::header::HeaderValue::new(Self::name(), self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn a_letter_keeps_what_people_typed_out_of_the_markup() {
        let config = Config::for_test("postgres://u:p@db/app".into(), PathBuf::from("./uploads"));
        let mailer = Mailer::from_config(&config);
        let letter = Letter {
            subject: "x".into(),
            paragraphs: vec!["<script>alert(1)</script>\nบรรทัดสอง".into()],
            button: Some(("เปิด".into(), "/chat?room=1&x=\"2\"".into())),
            ..Letter::default()
        };
        let html = mailer.as_html(&letter);
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;<br>บรรทัดสอง"));
        assert!(html.contains("href=\"http://localhost:3000/chat?room=1&amp;x=&quot;2&quot;\""));
        assert!(mailer.as_text(&letter).contains("เปิด:\nhttp://localhost:3000/chat?room=1"));
    }
}
