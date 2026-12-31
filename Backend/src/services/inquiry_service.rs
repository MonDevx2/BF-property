use crate::dto::inquiry::{CreateInquiryReplyRequest, CreateInquiryRequest};
use crate::error::{AppError, AppResult};
use crate::models::inquiry::{
    ContactInquiry, InquiryReply, InquiryThreadSummary, MyInquiriesResponse,
};
use crate::services::notice::{Lang, Notice};
use crate::services::notification_service;
use crate::utils::mailer::{Letter, Mailer};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_inquiry(
    pool: &PgPool,
    mailer: &Mailer,
    property_id: Uuid,
    sender_user_id: Option<Uuid>,
    req: CreateInquiryRequest,
) -> AppResult<ContactInquiry> {
    let prop: Option<(Uuid, String, String, bool)> = sqlx::query_as(
        "SELECT owner_id, name, contact_email, is_public FROM properties WHERE id = $1",
    )
    .bind(property_id)
    .fetch_optional(pool)
    .await?;

    let (owner_id, prop_name, owner_email, is_public) =
        prop.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if !is_public {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    let message = req.message.unwrap_or_default().trim().to_string();
    let preferred_time = req
        .preferred_time
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let inquiry: ContactInquiry = sqlx::query_as(
        r#"
        INSERT INTO contact_inquiries (
            property_id, sender_user_id, name, email, phone, message,
            preferred_date, preferred_time, appointment_status
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending')
        RETURNING id, property_id, sender_user_id, name, email, phone, message,
                  preferred_date, preferred_time, appointment_status, created_at
        "#,
    )
    .bind(property_id)
    .bind(sender_user_id)
    .bind(req.name.trim())
    .bind(req.email.trim())
    .bind(req.phone.trim())
    .bind(&message)
    .bind(req.preferred_date)
    .bind(&preferred_time)
    .fetch_one(pool)
    .await?;

    let notice = Notice::NewInquiry {
        listing: &prop_name,
        from: &inquiry.name,
    };
    let owner = notification_service::notify_or_log(pool, owner_id, &notice).await;
    let lang = owner.map_or(Lang::Th, |o| o.lang());
    let mut details = vec![
        format!("{}: {}", lang.pick("ชื่อ", "Name"), inquiry.name),
        format!("{}: {}", lang.pick("อีเมล", "Email"), inquiry.email),
        format!("{}: {}", lang.pick("โทร", "Phone"), inquiry.phone),
    ];
    if let Some(date) = inquiry.preferred_date {
        let time = inquiry.preferred_time.as_deref().unwrap_or_default();
        let label = lang.pick("อยากนัดดู", "Preferred viewing");
        details.push(format!("{label}: {date} {time}").trim_end().to_string());
    }
    if !inquiry.message.is_empty() {
        details.push(format!("{}: {}", lang.pick("ข้อความ", "Message"), inquiry.message));
    }
    mailer.send_soon(
        &owner_email,
        Letter {
            subject: format!("BF-property: {}", notice.title(lang)),
            paragraphs: vec![notice.body(lang), details.join("\n")],
            button: Some((notice.action(lang).to_string(), notice.link())),
            ..Letter::default()
        },
    );

    Ok(inquiry)
}

pub async fn list_property_inquiries(
    pool: &PgPool,
    property_id: Uuid,
    user_id: Uuid,
) -> AppResult<Vec<ContactInquiry>> {
    let prop: Option<(Uuid,)> = sqlx::query_as("SELECT owner_id FROM properties WHERE id = $1")
        .bind(property_id)
        .fetch_optional(pool)
        .await?;

    let (owner_id,) = prop.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if owner_id != user_id {
        return Err(AppError::Forbidden(
            "Only the listing owner can view inquiries".to_string(),
        ));
    }

    let items: Vec<ContactInquiry> = sqlx::query_as(
        r#"
        SELECT id, property_id, sender_user_id, name, email, phone, message,
               preferred_date, preferred_time, appointment_status, created_at
        FROM contact_inquiries
        WHERE property_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(property_id)
    .fetch_all(pool)
    .await?;

    Ok(items)
}

pub async fn list_my_inquiries(
    pool: &PgPool,
    user_id: Uuid,
    user_email: &str,
    email_verified: bool,
) -> AppResult<MyInquiriesResponse> {
    let received: Vec<InquiryThreadSummary> = sqlx::query_as(
        r#"
        SELECT ci.id, ci.property_id, p.name AS property_name, p.slug AS property_slug,
               ci.sender_user_id, ci.name, ci.email, ci.phone, ci.message,
               ci.preferred_date, ci.preferred_time, ci.appointment_status,
               COALESCE((SELECT COUNT(*) FROM inquiry_replies r WHERE r.inquiry_id = ci.id), 0) AS reply_count,
               ci.created_at
        FROM contact_inquiries ci
        JOIN properties p ON p.id = ci.property_id
        WHERE p.owner_id = $1
        ORDER BY ci.created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let sent: Vec<InquiryThreadSummary> = if email_verified {
        sqlx::query_as(
            r#"
            SELECT ci.id, ci.property_id, p.name AS property_name, p.slug AS property_slug,
                   ci.sender_user_id, ci.name, ci.email, ci.phone, ci.message,
                   ci.preferred_date, ci.preferred_time, ci.appointment_status,
                   COALESCE((SELECT COUNT(*) FROM inquiry_replies r WHERE r.inquiry_id = ci.id), 0) AS reply_count,
                   ci.created_at
            FROM contact_inquiries ci
            JOIN properties p ON p.id = ci.property_id
            WHERE ci.sender_user_id = $1
               OR (ci.sender_user_id IS NULL AND LOWER(ci.email) = LOWER($2))
            ORDER BY ci.created_at DESC
            "#,
        )
        .bind(user_id)
        .bind(user_email)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            r#"
            SELECT ci.id, ci.property_id, p.name AS property_name, p.slug AS property_slug,
                   ci.sender_user_id, ci.name, ci.email, ci.phone, ci.message,
                   ci.preferred_date, ci.preferred_time, ci.appointment_status,
                   COALESCE((SELECT COUNT(*) FROM inquiry_replies r WHERE r.inquiry_id = ci.id), 0) AS reply_count,
                   ci.created_at
            FROM contact_inquiries ci
            JOIN properties p ON p.id = ci.property_id
            WHERE ci.sender_user_id = $1
            ORDER BY ci.created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?
    };

    Ok(MyInquiriesResponse { received, sent })
}

struct InquiryAccessRow {
    id: Uuid,
    property_name: String,
    owner_id: Uuid,
    owner_email: String,
    sender_user_id: Option<Uuid>,
    sender_email: String,
}

async fn load_inquiry_access(pool: &PgPool, inquiry_id: Uuid) -> AppResult<InquiryAccessRow> {
    let row: Option<(Uuid, String, Uuid, String, Option<Uuid>, String)> = sqlx::query_as(
        r#"
        SELECT ci.id, p.name, p.owner_id, p.contact_email, ci.sender_user_id, ci.email
        FROM contact_inquiries ci
        JOIN properties p ON p.id = ci.property_id
        WHERE ci.id = $1
        "#,
    )
    .bind(inquiry_id)
    .fetch_optional(pool)
    .await?;

    let (id, property_name, owner_id, owner_email, sender_user_id, sender_email) =
        row.ok_or_else(|| AppError::NotFound("Inquiry not found".to_string()))?;

    Ok(InquiryAccessRow {
        id,
        property_name,
        owner_id,
        owner_email,
        sender_user_id,
        sender_email,
    })
}

fn ensure_participant(
    access: &InquiryAccessRow,
    user_id: Uuid,
    user_email: &str,
    user_role: &str,
    email_verified: bool,
) -> AppResult<&'static str> {
    if user_role == "admin" {
        return Ok("admin");
    }
    if access.owner_id == user_id {
        return Ok("owner");
    }
    if access.sender_user_id == Some(user_id) {
        return Ok("buyer");
    }
    if access.sender_user_id.is_none()
        && email_verified
        && access.sender_email.eq_ignore_ascii_case(user_email)
    {
        return Ok("buyer");
    }
    Err(AppError::Forbidden(
        "You do not have access to this inquiry thread".to_string(),
    ))
}

pub async fn list_replies(
    pool: &PgPool,
    inquiry_id: Uuid,
    user_id: Uuid,
    user_email: &str,
    user_role: &str,
    email_verified: bool,
) -> AppResult<Vec<InquiryReply>> {
    let access = load_inquiry_access(pool, inquiry_id).await?;
    ensure_participant(&access, user_id, user_email, user_role, email_verified)?;

    let replies: Vec<InquiryReply> = sqlx::query_as(
        r#"
        SELECT id, inquiry_id, sender_user_id, sender_name, sender_role, message, created_at
        FROM inquiry_replies
        WHERE inquiry_id = $1
        ORDER BY created_at ASC
        "#,
    )
    .bind(inquiry_id)
    .fetch_all(pool)
    .await?;

    Ok(replies)
}

#[allow(clippy::too_many_arguments)]
pub async fn add_reply(
    pool: &PgPool,
    mailer: &Mailer,
    inquiry_id: Uuid,
    user_id: Uuid,
    user_email: &str,
    user_role: &str,
    email_verified: bool,
    req: CreateInquiryReplyRequest,
) -> AppResult<InquiryReply> {
    let access = load_inquiry_access(pool, inquiry_id).await?;
    let role_label = ensure_participant(&access, user_id, user_email, user_role, email_verified)?;

    let display_name: String = sqlx::query_scalar("SELECT display_name FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?
        .unwrap_or_else(|| user_email.to_string());

    let reply: InquiryReply = sqlx::query_as(
        r#"
        INSERT INTO inquiry_replies (inquiry_id, sender_user_id, sender_name, sender_role, message)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, inquiry_id, sender_user_id, sender_name, sender_role, message, created_at
        "#,
    )
    .bind(access.id)
    .bind(user_id)
    .bind(&display_name)
    .bind(role_label)
    .bind(req.message.trim())
    .fetch_one(pool)
    .await?;

    let (target_user_id, target_email) = if role_label == "owner" || role_label == "admin" {
        (access.sender_user_id, access.sender_email.clone())
    } else {
        (Some(access.owner_id), access.owner_email.clone())
    };
    let notice = Notice::InquiryReply {
        listing: &access.property_name,
        from: &display_name,
        message: &reply.message,
    };
    tell_by_mail_too(pool, mailer, target_user_id, &target_email, &notice).await;

    Ok(reply)
}

/// A guest without an account gets the mail only, in Thai.
async fn tell_by_mail_too(
    pool: &PgPool,
    mailer: &Mailer,
    user_id: Option<Uuid>,
    email: &str,
    notice: &Notice<'_>,
) {
    let reader = match user_id {
        Some(id) => notification_service::notify_or_log(pool, id, notice).await,
        None => None,
    };
    mailer.send_notice(email, reader.map_or(Lang::Th, |r| r.lang()), notice);
}

pub async fn update_appointment_status(
    pool: &PgPool,
    mailer: &Mailer,
    inquiry_id: Uuid,
    user_id: Uuid,
    user_role: &str,
    status: &str,
) -> AppResult<ContactInquiry> {
    let normalized = status.trim().to_ascii_lowercase();
    if !matches!(
        normalized.as_str(),
        "pending" | "confirmed" | "declined" | "completed"
    ) {
        return Err(AppError::Validation(
            "appointment_status must be pending, confirmed, declined, or completed".to_string(),
            None,
        ));
    }

    let access = load_inquiry_access(pool, inquiry_id).await?;
    if user_role != "admin" && access.owner_id != user_id {
        return Err(AppError::Forbidden(
            "Only the listing owner or admin can update appointment status".to_string(),
        ));
    }

    let updated: ContactInquiry = sqlx::query_as(
        r#"
        UPDATE contact_inquiries
        SET appointment_status = $1
        WHERE id = $2
        RETURNING id, property_id, sender_user_id, name, email, phone, message,
                  preferred_date, preferred_time, appointment_status, created_at
        "#,
    )
    .bind(&normalized)
    .bind(inquiry_id)
    .fetch_one(pool)
    .await?;

    let notice = Notice::Appointment {
        listing: &access.property_name,
        status: &normalized,
    };
    tell_by_mail_too(
        pool,
        mailer,
        access.sender_user_id,
        &access.sender_email,
        &notice,
    )
    .await;

    Ok(updated)
}
