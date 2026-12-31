//! Deleting an account. Everything that describes the person goes away at once. What belongs to
//! other people too (their side of a chat, an inquiry they received, a review, a booking at the
//! hotel) stays, without the person's name and contact details.

use crate::error::{AppError, AppResult};
use crate::models::role;
use crate::services::audit_service;
use crate::services::notification_service::lang_of;
use crate::services::property_service::remove_unused_images;
use crate::utils::mailer::{Letter, Mailer};
use crate::utils::password::verify_password_async;
use crate::utils::upload::remove_local_upload_if_owned;
use serde_json::{json, Value};
use sqlx::PgPool;
use std::path::Path;
use uuid::Uuid;

/// Shown to other people in place of the name
const NAME: &str = "บัญชีที่ลบแล้ว";
/// Addresses here can never receive mail (RFC 2606)
const MAIL_DOMAIN: &str = "@deleted.invalid";

pub fn is_deleted_address(email: &str) -> bool {
    email.ends_with(MAIL_DOMAIN)
}

/// Whole rows that describe only this person
const FORGET: [&str; 16] = [
    "DELETE FROM refresh_tokens WHERE user_id = $1",
    "DELETE FROM password_reset_tokens WHERE user_id = $1",
    "DELETE FROM email_verification_tokens WHERE user_id = $1",
    "DELETE FROM favorites WHERE user_id = $1",
    "DELETE FROM saved_searches WHERE user_id = $1",
    "DELETE FROM notifications WHERE user_id = $1",
    "DELETE FROM push_subscriptions WHERE user_id = $1",
    "DELETE FROM chat_unread_mails WHERE user_id = $1",
    "DELETE FROM user_blocks WHERE blocker_id = $1",
    "DELETE FROM role_applications WHERE user_id = $1",
    "DELETE FROM agency_members WHERE user_id = $1",
    "DELETE FROM agencies WHERE owner_id = $1",
    // The customers in an agent's CRM are other people, and nobody could reach this list again
    "DELETE FROM agent_leads WHERE owner_id = $1",
    // A rental that no tenant shares, and the contracts of the others
    "DELETE FROM rentals WHERE owner_id = $1 AND tenant_id IS NULL",
    "DELETE FROM rental_files WHERE rental_id IN (SELECT id FROM rentals WHERE owner_id = $1)",
    "DELETE FROM subscriptions WHERE LOWER(email) = (SELECT LOWER(email) FROM users WHERE id = $1)",
];

/// Rows that other people still see. $2 is the name and $3 the address that replace the person's own.
const CLEAR: [&str; 13] = [
    // What was paid stays as a record, without the slip and its bank details
    "UPDATE boost_orders SET slip = NULL, status = CASE WHEN status = 'paid' THEN status ELSE 'cancelled' END
     WHERE owner_id = $1",
    // The tenant keeps the bills they paid
    "UPDATE rental_bills SET status = 'cancelled', slip = NULL, slip_hash = NULL
     WHERE status NOT IN ('paid', 'cancelled') AND rental_id IN (SELECT id FROM rentals WHERE owner_id = $1)",
    "UPDATE rentals SET ended_on = COALESCE(ended_on, CURRENT_DATE), promptpay_id = '', tenant_phone = ''
     WHERE owner_id = $1",
    // The owner keeps the contract they wrote and what was paid, without the pictures the tenant sent
    "UPDATE rental_bills SET slip = NULL, slip_hash = NULL, status = CASE WHEN status = 'checking' THEN 'waiting' ELSE status END
     WHERE rental_id IN (SELECT id FROM rentals WHERE tenant_id = $1)",
    "DELETE FROM rental_repair_photos WHERE repair_id IN
     (SELECT p.id FROM rental_repairs p JOIN rentals r ON r.id = p.rental_id WHERE r.tenant_id = $1 AND NOT p.by_owner)",
    "UPDATE rentals SET tenant_id = NULL WHERE tenant_id = $1",
    "UPDATE contact_inquiries SET name = $2, email = $3, phone = '' WHERE sender_user_id = $1",
    "UPDATE inquiry_replies SET sender_name = $2 WHERE sender_user_id = $1",
    "UPDATE property_reports SET reporter_email = NULL WHERE reporter_user_id = $1",
    "UPDATE agent_leads SET contact_name = $2, contact_phone = '', contact_email = $3 WHERE contact_user_id = $1",
    // Failed sign-ins are written with the address only
    "UPDATE security_audit_logs l
     SET actor_email = CASE WHEN l.actor_user_id = u.id OR LOWER(l.actor_email) = LOWER(u.email)
                            THEN NULL ELSE l.actor_email END,
         metadata = l.metadata - 'target_email'
     FROM users u
     WHERE u.id = $1 AND (l.actor_user_id = u.id OR l.target_id = u.id::text OR LOWER(l.actor_email) = LOWER(u.email))",
    // Chats hang on the listing, so an empty listing stays behind, visible to nobody
    "UPDATE properties SET status = 4, review_status = 'rejected', is_featured = FALSE, featured_until = NULL,
            building = NULL, detail = '', address = '', landmark = '', zip_code = '',
            latitude = DEFAULT, longitude = DEFAULT, first_image = NULL,
            outside_images = '[]'::jsonb, inside_images = '[]'::jsonb, nearby_places = '[]'::jsonb,
            virtual_tour_url = NULL, video_tour_url = NULL, contact_email = $3
     WHERE owner_id = $1",
    "UPDATE users SET display_name = $2, email = $3, password_hash = '!', photo_url = NULL, phone = NULL,
            gender = NULL, birthday = NULL, bio = '', agency_name = NULL, license_no = NULL,
            is_verified_agent = FALSE, role = 'user', email_verified_at = NULL, last_sign_in_at = NULL,
            token_version = token_version + 1, deleted_at = NOW()
     WHERE id = $1",
];

pub async fn delete_account(
    pool: &PgPool,
    upload_dir: &Path,
    mailer: &Mailer,
    user_id: Uuid,
    password: &str,
) -> AppResult<()> {
    let (email, hash, photo, old_role, is_hrm): (String, String, Option<String>, String, bool) =
        sqlx::query_as(
            "SELECT email, password_hash, photo_url, role, hrm_employee_id IS NOT NULL FROM users WHERE id = $1",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    if is_hrm {
        return Err(AppError::Forbidden(
            "This is a staff account from BF-HRM. HR closes it there.".to_string(),
        ));
    }
    if !verify_password_async(password.to_string(), hash).await {
        return Err(AppError::BadRequest("Password is incorrect".to_string()));
    }
    let lang = lang_of(pool, user_id).await;

    let mut tx = pool.begin().await?;
    if old_role == role::ADMIN {
        // Locked in one order, so two admins who leave at the same time cannot both be "not the last"
        let admins: Vec<Uuid> =
            sqlx::query_scalar("SELECT id FROM users WHERE role = 'admin' ORDER BY id FOR UPDATE")
                .fetch_all(&mut *tx)
                .await?;
        if admins == [user_id] {
            return Err(AppError::Conflict(
                "You are the only admin. Give another account the admin role first.".to_string(),
            ));
        }
    }
    let images: Vec<(Value, Value)> =
        sqlx::query_as("SELECT outside_images, inside_images FROM properties WHERE owner_id = $1")
            .bind(user_id)
            .fetch_all(&mut *tx)
            .await?;
    let bookings: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT reservation->>'confirmation_code' FROM hotel_bookings
        WHERE user_id = $1 AND reservation IS NOT NULL
          AND status IN ('PENDING', 'CONFIRMED', 'CHECKED_IN') AND check_out_date >= CURRENT_DATE
        ORDER BY check_in_date
        "#,
    )
    .bind(user_id)
    .fetch_all(&mut *tx)
    .await?;
    for sql in FORGET {
        sqlx::query(sql).bind(user_id).execute(&mut *tx).await?;
    }
    for sql in CLEAR {
        sqlx::query(sql)
            .bind(user_id)
            .bind(NAME)
            .bind(format!("{user_id}{MAIL_DOMAIN}"))
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    for (outside, inside) in images {
        remove_unused_images(pool, upload_dir, outside, inside).await;
    }
    if let Some(photo) = photo {
        remove_local_upload_if_owned(upload_dir, &photo).await;
    }
    audit_service::log_security_event(
        pool,
        Some(user_id),
        None,
        "account_deleted",
        Some("user"),
        Some(&user_id.to_string()),
        json!({}),
    )
    .await;

    let mut paragraphs = vec![lang
        .pick(
            "ลบบัญชี BF-property ของคุณแล้ว ประกาศของคุณถูกนำออกจากเว็บ และข้อมูลส่วนตัวถูกลบออกจากระบบ",
            "Your BF-property account is deleted. Your listings are off the site and your personal details are gone.",
        )
        .to_string()];
    if !bookings.is_empty() {
        paragraphs.push(format!(
            "{} {}",
            lang.pick(
                "การจองโรงแรมของคุณยังอยู่กับ BFhotel ติดต่อโรงแรมโดยแจ้งรหัส",
                "Your hotel bookings are still valid at BFhotel. Contact the hotel with this code:",
            ),
            bookings.join(", ")
        ));
    }
    mailer.send_soon(
        &email,
        Letter {
            subject: lang
                .pick("BF-property: ลบบัญชีของคุณแล้ว", "BF-property: Your account is deleted")
                .to_string(),
            paragraphs,
            ..Letter::default()
        },
    );
    Ok(())
}
