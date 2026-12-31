//! The newsletter: people confirm by mail first, get the week's new listings once a week if the
//! server's owner turned that on, and leave with one press.

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::models::inquiry::Subscription;
use crate::services::notice::{thousands, Lang};
use crate::utils::mailer::{Letter, Mailer};
use chrono::{DateTime, Datelike, FixedOffset, Timelike, Utc};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use sqlx::PgPool;
use uuid::Uuid;

const ISSUE_HOUR: u32 = 9;
const LISTINGS_PER_ISSUE: i64 = 10;

fn seal(secret: &str, purpose: &str, id: Uuid) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes any key");
    mac.update(format!("newsletter:{purpose}:{id}").as_bytes());
    mac
}

/// A link that works without signing in, for one purpose and one address
fn token(secret: &str, purpose: &str, id: Uuid) -> String {
    format!("{id}.{}", hex::encode(seal(secret, purpose, id).finalize().into_bytes()))
}

fn read_token(secret: &str, purpose: &str, raw: &str) -> AppResult<Uuid> {
    let bad = || AppError::BadRequest("This link is not valid".to_string());
    let (id, tag) = raw.trim().split_once('.').ok_or_else(bad)?;
    let id = Uuid::parse_str(id).map_err(|_| bad())?;
    let tag = hex::decode(tag).map_err(|_| bad())?;
    seal(secret, purpose, id).verify_slice(&tag).map_err(|_| bad())?;
    Ok(id)
}

pub async fn subscribe(
    pool: &PgPool,
    config: &Config,
    mailer: &Mailer,
    email: &str,
    locale: &str,
) -> AppResult<Subscription> {
    let locale = if matches!(locale, "en" | "zh") { locale } else { "th" };
    let sub: Subscription = sqlx::query_as(
        r#"
        INSERT INTO subscriptions (email, locale) VALUES ($1, $2)
        ON CONFLICT (email) DO UPDATE SET locale = EXCLUDED.locale
        RETURNING id, email, subscribed_at
        "#,
    )
    .bind(email.trim().to_ascii_lowercase())
    .bind(locale)
    .fetch_one(pool)
    .await?;

    // Not again within the hour, so the form cannot fill a stranger's inbox
    let ask = sqlx::query(
        r#"
        UPDATE subscriptions SET asked_at = NOW()
        WHERE id = $1 AND confirmed_at IS NULL
          AND (asked_at IS NULL OR asked_at < NOW() - INTERVAL '1 hour')
        "#,
    )
    .bind(sub.id)
    .execute(pool)
    .await?;
    if ask.rows_affected() == 1 {
        let lang = Lang::of(locale);
        mailer.send_soon(
            &sub.email,
            Letter {
                subject: lang
                    .pick("BF-property: ยืนยันการรับข่าวสาร", "BF-property: Confirm the newsletter")
                    .to_string(),
                paragraphs: vec![lang
                    .pick(
                        "มีคนใส่อีเมลนี้เพื่อรับประกาศใหม่จาก BF-property กดปุ่มด้านล่างถ้าเป็นคุณ",
                        "Someone entered this email to get new listings from BF-property. Press the button if it was you.",
                    )
                    .to_string()],
                button: Some((
                    lang.pick("ยืนยันรับข่าวสาร", "Confirm").to_string(),
                    format!("/newsletter#confirm={}", token(&config.jwt_secret, "confirm", sub.id)),
                )),
                small_print: Some(
                    lang.pick(
                        "ถ้าไม่ใช่คุณ ไม่ต้องทำอะไร เราจะไม่ส่งข่าวสารมา",
                        "If it was not you, do nothing and no newsletter will come.",
                    )
                    .to_string(),
                ),
                unsubscribe: None,
            },
        );
    }
    Ok(sub)
}

pub async fn confirm(pool: &PgPool, config: &Config, raw: &str) -> AppResult<()> {
    let id = read_token(&config.jwt_secret, "confirm", raw)?;
    let done = sqlx::query(
        "UPDATE subscriptions SET confirmed_at = COALESCE(confirmed_at, NOW()) WHERE id = $1",
    )
    .bind(id)
    .execute(pool)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::BadRequest("This link is not valid".to_string()));
    }
    Ok(())
}

/// Leaves nothing behind. A second press on the same link is fine too.
pub async fn unsubscribe(pool: &PgPool, config: &Config, raw: &str) -> AppResult<()> {
    let id = read_token(&config.jwt_secret, "leave", raw)?;
    sqlx::query("DELETE FROM subscriptions WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

/// Whether the weekly issue goes out at this moment, in Thai time
fn is_time(now: DateTime<Utc>, weekday: u32) -> bool {
    let bangkok = now.with_timezone(&FixedOffset::east_opt(7 * 3600).expect("a real offset"));
    bangkok.weekday().number_from_monday() == weekday && bangkok.hour() >= ISSUE_HOUR
}

pub async fn send_weekly_issue(
    pool: &PgPool,
    config: &Config,
    mailer: &Mailer,
    now: DateTime<Utc>,
) -> AppResult<usize> {
    let Some(weekday) = config.newsletter_weekday else {
        return Ok(0);
    };
    if !mailer.is_configured() || !is_time(now, weekday) {
        return Ok(0);
    }
    let fresh: Vec<(String, String, String, i64, String)> = sqlx::query_as(
        r#"
        SELECT name, slug, province, price, listing_intent FROM properties
        WHERE is_public AND announced_at > $1 - INTERVAL '7 days'
        ORDER BY is_verified DESC, view_count DESC, announced_at DESC
        LIMIT $2
        "#,
    )
    .bind(now)
    .bind(LISTINGS_PER_ISSUE)
    .fetch_all(pool)
    .await?;
    if fresh.is_empty() {
        return Ok(0);
    }

    // Marked before sending. After a crash someone may miss a week, but nobody gets it twice.
    let readers: Vec<(Uuid, String, String)> = sqlx::query_as(
        r#"
        UPDATE subscriptions SET last_issue_at = $1
        WHERE confirmed_at IS NOT NULL
          AND (last_issue_at IS NULL OR last_issue_at < $1 - INTERVAL '6 days')
        RETURNING id, email, locale
        "#,
    )
    .bind(now)
    .fetch_all(pool)
    .await?;
    for (id, email, locale) in &readers {
        let lang = Lang::of(locale);
        let mut paragraphs = vec![lang
            .pick("ประกาศใหม่ในสัปดาห์นี้", "New listings this week")
            .to_string()];
        paragraphs.extend(fresh.iter().map(|(name, slug, province, price, intent)| {
            let per = match (intent.as_str(), lang) {
                ("rent", Lang::Th) => "บาทต่อเดือน",
                ("rent", Lang::En) => "THB a month",
                (_, Lang::Th) => "บาท",
                (_, Lang::En) => "THB",
            };
            let page = mailer.link(&format!("/properties/{slug}"));
            format!("{name} ({province})\n{} {per}\n{page}", thousands(*price))
        }));
        mailer.send_soon(
            email,
            Letter {
                subject: lang
                    .pick("BF-property: ประกาศใหม่ประจำสัปดาห์", "BF-property: New listings this week")
                    .to_string(),
                paragraphs,
                button: Some((
                    lang.pick("ดูประกาศทั้งหมด", "See all listings").to_string(),
                    "/properties".to_string(),
                )),
                small_print: Some(
                    lang.pick(
                        "คุณได้รับอีเมลนี้เพราะยืนยันรับข่าวสารไว้ เลิกรับได้ที่นี่:",
                        "You confirmed that you want this mail. To stop it:",
                    )
                    .to_string(),
                ),
                unsubscribe: Some(format!(
                    "/newsletter#leave={}",
                    token(&config.jwt_secret, "leave", *id)
                )),
            },
        );
    }
    Ok(readers.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_works_for_its_own_purpose_only() {
        let id = Uuid::new_v4();
        let leave = token("secret", "leave", id);
        assert_eq!(read_token("secret", "leave", &leave).unwrap(), id);
        assert!(read_token("secret", "confirm", &leave).is_err());
        assert!(read_token("other", "leave", &leave).is_err());
        assert!(read_token("secret", "leave", &format!("{}.{}", Uuid::new_v4(), &leave[37..])).is_err());
        assert!(read_token("secret", "leave", "nonsense").is_err());
    }

    #[test]
    fn goes_out_on_the_chosen_morning_in_thailand() {
        let at = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
        // 4 January 2027 is a Monday
        assert!(is_time(at("2027-01-04T02:00:00Z"), 1));
        assert!(!is_time(at("2027-01-04T01:59:00Z"), 1));
        assert!(!is_time(at("2027-01-04T18:00:00Z"), 1)); // Tuesday already
        assert!(!is_time(at("2027-01-05T03:00:00Z"), 1));
    }
}
