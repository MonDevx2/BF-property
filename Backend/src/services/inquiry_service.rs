use crate::dto::inquiry::CreateInquiryRequest;
use crate::error::{AppError, AppResult};
use crate::models::inquiry::{ContactInquiry, Subscription};
use crate::utils::mailer::Mailer;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_inquiry(
    pool: &PgPool,
    mailer: &Mailer,
    property_id: Uuid,
    req: CreateInquiryRequest,
) -> AppResult<ContactInquiry> {
    let prop: Option<(String, String, i16)> =
        sqlx::query_as("SELECT name, contact_email, status FROM properties WHERE id = $1")
            .bind(property_id)
            .fetch_optional(pool)
            .await?;

    let (prop_name, owner_email, status) =
        prop.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if status == 4 {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    let message = req.message.unwrap_or_default().trim().to_string();
    let inquiry: ContactInquiry = sqlx::query_as(
        r#"
        INSERT INTO contact_inquiries (property_id, name, email, phone, message)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, property_id, name, email, phone, message, created_at
        "#,
    )
    .bind(property_id)
    .bind(req.name.trim())
    .bind(req.email.trim())
    .bind(req.phone.trim())
    .bind(&message)
    .fetch_one(pool)
    .await?;

    let body = format!(
        "Your listing \"{prop_name}\" received a new inquiry!\n\n\
        Name: {}\nEmail: {}\nPhone: {}\nMessage: {}\n",
        inquiry.name, inquiry.email, inquiry.phone, inquiry.message
    );
    mailer
        .send_email(
            &owner_email,
            &format!("BF-property: New inquiry for {prop_name}"),
            &body,
        )
        .await;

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

    let (owner_id,) =
        prop.ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;
    if owner_id != user_id {
        return Err(AppError::Forbidden(
            "Only the listing owner can view inquiries".to_string(),
        ));
    }

    let items: Vec<ContactInquiry> = sqlx::query_as(
        r#"
        SELECT id, property_id, name, email, phone, message, created_at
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

pub async fn subscribe_email(pool: &PgPool, email: &str) -> AppResult<Subscription> {
    let normalized = email.trim().to_ascii_lowercase();
    let sub: Subscription = sqlx::query_as(
        r#"
        INSERT INTO subscriptions (email) VALUES ($1)
        ON CONFLICT (email) DO UPDATE SET email = EXCLUDED.email
        RETURNING id, email, subscribed_at
        "#,
    )
    .bind(&normalized)
    .fetch_one(pool)
    .await?;

    Ok(sub)
}
