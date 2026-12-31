use crate::dto::crm::{CreateAgentReviewRequest, CreateLeadRequest, UpdateLeadRequest};
use crate::error::{AppError, AppResult};
use crate::models::agency::TeamLead;
use crate::models::market::{
    AgentLeadDto, AgentReviewDto, AgentReviewsResponse, CalendarEventDto,
};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

pub const ALLOWED_LEAD_STAGES: &[&str] = &[
    "new",
    "contacted",
    "viewing",
    "negotiating",
    "closed",
    "lost",
];

fn normalize_lead_stage(raw: Option<&str>) -> AppResult<&'static str> {
    let val = raw.unwrap_or("new").trim().to_ascii_lowercase();
    ALLOWED_LEAD_STAGES
        .iter()
        .copied()
        .find(|s| *s == val)
        .ok_or_else(|| {
            AppError::Validation(
                "stage must be one of: new, contacted, viewing, negotiating, closed, lost"
                    .to_string(),
                None,
            )
        })
}

pub async fn has_verified_interaction(
    pool: &PgPool,
    agent_id: Uuid,
    reviewer_id: Uuid,
) -> AppResult<bool> {
    let interacted: bool = sqlx::query_scalar(
        r#"
        SELECT (
            EXISTS (
                SELECT 1 FROM chat_rooms
                WHERE (seller_id = $1 AND buyer_id = $2)
                   OR (seller_id = $2 AND buyer_id = $1)
            )
            OR EXISTS (
                SELECT 1 FROM contact_inquiries ci
                JOIN properties p ON p.id = ci.property_id
                WHERE p.owner_id = $1 AND ci.sender_user_id = $2
            )
        )
        "#,
    )
    .bind(agent_id)
    .bind(reviewer_id)
    .fetch_one(pool)
    .await?;
    Ok(interacted)
}

pub async fn list_agent_reviews(
    pool: &PgPool,
    agent_id: Uuid,
    viewer_id: Option<Uuid>,
) -> AppResult<AgentReviewsResponse> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
        .bind(agent_id)
        .fetch_one(pool)
        .await?;
    if !exists {
        return Err(AppError::NotFound("Agent not found".to_string()));
    }

    #[derive(FromRow)]
    struct ReviewRow {
        id: Uuid,
        agent_id: Uuid,
        reviewer_id: Uuid,
        reviewer_name: String,
        reviewer_photo_url: Option<String>,
        property_id: Option<Uuid>,
        property_name: Option<String>,
        rating: i16,
        comment: String,
        is_verified_interaction: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    }

    let rows: Vec<ReviewRow> = sqlx::query_as(
        r#"
        SELECT r.id, r.agent_id, r.reviewer_id, u.display_name AS reviewer_name,
               u.photo_url AS reviewer_photo_url, r.property_id, p.name AS property_name,
               r.rating, r.comment, r.is_verified_interaction, r.created_at, r.updated_at
        FROM agent_reviews r
        JOIN users u ON u.id = r.reviewer_id
        LEFT JOIN properties p ON p.id = r.property_id
        WHERE r.agent_id = $1
        ORDER BY r.updated_at DESC
        LIMIT 100
        "#,
    )
    .bind(agent_id)
    .fetch_all(pool)
    .await?;

    let (avg_rating, review_count): (f64, i64) = sqlx::query_as(
        "SELECT COALESCE(AVG(rating::double precision), 0.0), COUNT(*)::bigint FROM agent_reviews WHERE agent_id = $1",
    )
    .bind(agent_id)
    .fetch_one(pool)
    .await?;

    let can_review = match viewer_id {
        Some(vid) if vid != agent_id => has_verified_interaction(pool, agent_id, vid).await?,
        _ => false,
    };

    let items = rows
        .into_iter()
        .map(|r| AgentReviewDto {
            id: r.id,
            agent_id: r.agent_id,
            reviewer_id: r.reviewer_id,
            reviewer_name: r.reviewer_name,
            reviewer_photo_url: r.reviewer_photo_url,
            property_id: r.property_id,
            property_name: r.property_name,
            rating: r.rating,
            comment: r.comment,
            is_verified_interaction: r.is_verified_interaction,
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
        .collect();

    Ok(AgentReviewsResponse {
        agent_id,
        avg_rating: (avg_rating * 100.0).round() / 100.0,
        review_count,
        can_review,
        items,
    })
}

pub async fn create_or_update_review(
    pool: &PgPool,
    agent_id: Uuid,
    reviewer_id: Uuid,
    req: CreateAgentReviewRequest,
) -> AppResult<AgentReviewDto> {
    if agent_id == reviewer_id {
        return Err(AppError::BadRequest(
            "You cannot review your own agent profile".to_string(),
        ));
    }

    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
        .bind(agent_id)
        .fetch_one(pool)
        .await?;
    if !exists {
        return Err(AppError::NotFound("Agent not found".to_string()));
    }

    if !has_verified_interaction(pool, agent_id, reviewer_id).await? {
        return Err(AppError::Forbidden(
            "Only users who have chatted or submitted an inquiry with this agent can leave a review"
                .to_string(),
        ));
    }

    if let Some(prop_id) = req.property_id {
        let valid_prop: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM properties WHERE id = $1 AND owner_id = $2)",
        )
        .bind(prop_id)
        .bind(agent_id)
        .fetch_one(pool)
        .await?;
        if !valid_prop {
            return Err(AppError::Validation(
                "Referenced property does not belong to this agent".to_string(),
                None,
            ));
        }
    }

    let comment = req.comment.unwrap_or_default().trim().to_string();

    let (review_id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO agent_reviews (agent_id, reviewer_id, property_id, rating, comment, is_verified_interaction)
        VALUES ($1, $2, $3, $4, $5, TRUE)
        ON CONFLICT (agent_id, reviewer_id)
        DO UPDATE SET
            property_id = EXCLUDED.property_id,
            rating = EXCLUDED.rating,
            comment = EXCLUDED.comment,
            is_verified_interaction = TRUE,
            updated_at = NOW()
        RETURNING id
        "#,
    )
    .bind(agent_id)
    .bind(reviewer_id)
    .bind(req.property_id)
    .bind(req.rating)
    .bind(&comment)
    .fetch_one(pool)
    .await?;

    #[derive(FromRow)]
    struct ReviewOut {
        id: Uuid,
        agent_id: Uuid,
        reviewer_id: Uuid,
        reviewer_name: String,
        reviewer_photo_url: Option<String>,
        property_id: Option<Uuid>,
        property_name: Option<String>,
        rating: i16,
        comment: String,
        is_verified_interaction: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    }

    let row: ReviewOut = sqlx::query_as(
        r#"
        SELECT r.id, r.agent_id, r.reviewer_id, u.display_name AS reviewer_name,
               u.photo_url AS reviewer_photo_url, r.property_id, p.name AS property_name,
               r.rating, r.comment, r.is_verified_interaction, r.created_at, r.updated_at
        FROM agent_reviews r
        JOIN users u ON u.id = r.reviewer_id
        LEFT JOIN properties p ON p.id = r.property_id
        WHERE r.id = $1
        "#,
    )
    .bind(review_id)
    .fetch_one(pool)
    .await?;

    Ok(AgentReviewDto {
        id: row.id,
        agent_id: row.agent_id,
        reviewer_id: row.reviewer_id,
        reviewer_name: row.reviewer_name,
        reviewer_photo_url: row.reviewer_photo_url,
        property_id: row.property_id,
        property_name: row.property_name,
        rating: row.rating,
        comment: row.comment,
        is_verified_interaction: row.is_verified_interaction,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

#[derive(FromRow)]
struct LeadRow {
    id: Uuid,
    owner_id: Uuid,
    property_id: Option<Uuid>,
    property_name: Option<String>,
    property_slug: Option<String>,
    contact_user_id: Option<Uuid>,
    chat_room_id: Option<Uuid>,
    contact_name: String,
    contact_phone: String,
    contact_email: String,
    stage: String,
    budget: Option<i64>,
    notes: String,
    next_follow_up: Option<NaiveDate>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<LeadRow> for AgentLeadDto {
    fn from(r: LeadRow) -> Self {
        Self {
            id: r.id,
            owner_id: r.owner_id,
            property_id: r.property_id,
            property_name: r.property_name,
            property_slug: r.property_slug,
            contact_user_id: r.contact_user_id,
            chat_room_id: r.chat_room_id,
            contact_name: r.contact_name,
            contact_phone: r.contact_phone,
            contact_email: r.contact_email,
            stage: r.stage,
            budget: r.budget,
            notes: r.notes,
            next_follow_up: r.next_follow_up,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

async fn fetch_lead_dto(pool: &PgPool, id: Uuid, owner_id: Uuid) -> AppResult<AgentLeadDto> {
    let row: Option<LeadRow> = sqlx::query_as(
        r#"
        SELECT l.id, l.owner_id, l.property_id, p.name AS property_name, p.slug AS property_slug,
               l.contact_user_id, l.chat_room_id, l.contact_name, l.contact_phone, l.contact_email,
               l.stage, l.budget, l.notes, l.next_follow_up, l.created_at, l.updated_at
        FROM agent_leads l
        LEFT JOIN properties p ON p.id = l.property_id
        WHERE l.id = $1 AND l.owner_id = $2
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?;

    row.map(AgentLeadDto::from)
        .ok_or_else(|| AppError::NotFound("Lead not found".to_string()))
}

pub async fn list_leads(
    pool: &PgPool,
    owner_id: Uuid,
    stage: Option<&str>,
) -> AppResult<Vec<AgentLeadDto>> {
    let rows: Vec<LeadRow> = if let Some(raw) = stage.map(str::trim).filter(|s| !s.is_empty()) {
        let norm = normalize_lead_stage(Some(raw))?;
        sqlx::query_as(
            r#"
            SELECT l.id, l.owner_id, l.property_id, p.name AS property_name, p.slug AS property_slug,
                   l.contact_user_id, l.chat_room_id, l.contact_name, l.contact_phone, l.contact_email,
                   l.stage, l.budget, l.notes, l.next_follow_up, l.created_at, l.updated_at
            FROM agent_leads l
            LEFT JOIN properties p ON p.id = l.property_id
            WHERE l.owner_id = $1 AND l.stage = $2
            ORDER BY l.updated_at DESC
            LIMIT 200
            "#,
        )
        .bind(owner_id)
        .bind(norm)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            r#"
            SELECT l.id, l.owner_id, l.property_id, p.name AS property_name, p.slug AS property_slug,
                   l.contact_user_id, l.chat_room_id, l.contact_name, l.contact_phone, l.contact_email,
                   l.stage, l.budget, l.notes, l.next_follow_up, l.created_at, l.updated_at
            FROM agent_leads l
            LEFT JOIN properties p ON p.id = l.property_id
            WHERE l.owner_id = $1
            ORDER BY l.updated_at DESC
            LIMIT 200
            "#,
        )
        .bind(owner_id)
        .fetch_all(pool)
        .await?
    };

    Ok(rows.into_iter().map(AgentLeadDto::from).collect())
}

/// Every customer of the active agents in an agency, and of its owner.
pub async fn list_team_leads(pool: &PgPool, agency_id: Uuid) -> AppResult<Vec<TeamLead>> {
    #[derive(FromRow)]
    struct TeamLeadRow {
        owner_name: String,
        #[sqlx(flatten)]
        lead: LeadRow,
    }
    let rows: Vec<TeamLeadRow> = sqlx::query_as(
        r#"
        SELECT u.display_name AS owner_name,
               l.id, l.owner_id, l.property_id, p.name AS property_name, p.slug AS property_slug,
               l.contact_user_id, l.chat_room_id, l.contact_name, l.contact_phone, l.contact_email,
               l.stage, l.budget, l.notes, l.next_follow_up, l.created_at, l.updated_at
        FROM agent_leads l
        JOIN users u ON u.id = l.owner_id
        LEFT JOIN properties p ON p.id = l.property_id
        WHERE l.owner_id IN (
            SELECT owner_id FROM agencies WHERE id = $1
            UNION
            SELECT user_id FROM agency_members WHERE agency_id = $1 AND status = 'active'
        )
        ORDER BY l.updated_at DESC
        LIMIT 500
        "#,
    )
    .bind(agency_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| TeamLead {
            owner_name: r.owner_name,
            lead: r.lead.into(),
        })
        .collect())
}

pub async fn create_lead(
    pool: &PgPool,
    owner_id: Uuid,
    req: CreateLeadRequest,
) -> AppResult<AgentLeadDto> {
    let stage = normalize_lead_stage(req.stage.as_deref())?;
    let contact_name = req.contact_name.trim().to_string();
    if contact_name.is_empty() {
        return Err(AppError::Validation(
            "contact_name is required".to_string(),
            None,
        ));
    }

    if let Some(prop_id) = req.property_id {
        let owns_prop: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM properties WHERE id = $1 AND owner_id = $2)",
        )
        .bind(prop_id)
        .bind(owner_id)
        .fetch_one(pool)
        .await?;
        if !owns_prop {
            return Err(AppError::NotFound("Property not found".to_string()));
        }
    }

    if let Some(room_id) = req.chat_room_id {
        let in_room: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM chat_rooms WHERE id = $1 AND (seller_id = $2 OR buyer_id = $2))",
        )
        .bind(room_id)
        .bind(owner_id)
        .fetch_one(pool)
        .await?;
        if !in_room {
            return Err(AppError::NotFound("Chat room not found".to_string()));
        }
    }

    let (id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO agent_leads (
            owner_id, property_id, contact_user_id, chat_room_id,
            contact_name, contact_phone, contact_email,
            stage, budget, notes, next_follow_up
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
        RETURNING id
        "#,
    )
    .bind(owner_id)
    .bind(req.property_id)
    .bind(req.contact_user_id)
    .bind(req.chat_room_id)
    .bind(&contact_name)
    .bind(req.contact_phone.as_deref().unwrap_or("").trim())
    .bind(req.contact_email.as_deref().unwrap_or("").trim())
    .bind(stage)
    .bind(req.budget)
    .bind(req.notes.as_deref().unwrap_or("").trim())
    .bind(req.next_follow_up)
    .fetch_one(pool)
    .await?;

    fetch_lead_dto(pool, id, owner_id).await
}

pub async fn update_lead(
    pool: &PgPool,
    owner_id: Uuid,
    id: Uuid,
    req: UpdateLeadRequest,
) -> AppResult<AgentLeadDto> {
    let existing = fetch_lead_dto(pool, id, owner_id).await?;
    let next_stage = match req.stage.as_deref() {
        Some(raw) => normalize_lead_stage(Some(raw))?.to_string(),
        None => existing.stage,
    };
    let next_name = req
        .contact_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.contact_name);
    let next_phone = req
        .contact_phone
        .map(|s| s.trim().to_string())
        .unwrap_or(existing.contact_phone);
    let next_email = req
        .contact_email
        .map(|s| s.trim().to_string())
        .unwrap_or(existing.contact_email);
    let next_budget = req.budget.or(existing.budget);
    let next_notes = req
        .notes
        .map(|s| s.trim().to_string())
        .unwrap_or(existing.notes);
    let next_follow_up = if req.clear_follow_up == Some(true) {
        None
    } else {
        req.next_follow_up.or(existing.next_follow_up)
    };

    sqlx::query(
        r#"
        UPDATE agent_leads
        SET contact_name = $3,
            contact_phone = $4,
            contact_email = $5,
            stage = $6,
            budget = $7,
            notes = $8,
            next_follow_up = $9
        WHERE id = $1 AND owner_id = $2
        "#,
    )
    .bind(id)
    .bind(owner_id)
    .bind(&next_name)
    .bind(&next_phone)
    .bind(&next_email)
    .bind(&next_stage)
    .bind(next_budget)
    .bind(&next_notes)
    .bind(next_follow_up)
    .execute(pool)
    .await?;

    fetch_lead_dto(pool, id, owner_id).await
}

pub async fn delete_lead(pool: &PgPool, owner_id: Uuid, id: Uuid) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM agent_leads WHERE id = $1 AND owner_id = $2")
        .bind(id)
        .bind(owner_id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Lead not found".to_string()));
    }
    Ok(())
}

pub async fn list_calendar_events(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Vec<CalendarEventDto>> {
    let mut events = Vec::new();

    // 1. Viewing appointments from contact_inquiries
    #[derive(FromRow)]
    struct InquiryCalRow {
        id: Uuid,
        property_id: Uuid,
        property_name: String,
        counterparty_name: String,
        preferred_date: NaiveDate,
        preferred_time: Option<String>,
        appointment_status: String,
        message: String,
    }
    let inq_rows: Vec<InquiryCalRow> = sqlx::query_as(
        r#"
        SELECT ci.id, ci.property_id, p.name AS property_name,
               ci.name AS counterparty_name, ci.preferred_date, ci.preferred_time,
               ci.appointment_status, ci.message
        FROM contact_inquiries ci
        JOIN properties p ON p.id = ci.property_id
        WHERE ci.preferred_date IS NOT NULL
          AND (p.owner_id = $1 OR ci.sender_user_id = $1)
        ORDER BY ci.preferred_date ASC
        LIMIT 100
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    for r in inq_rows {
        events.push(CalendarEventDto {
            id: format!("inq-{}", r.id),
            source: "inquiry".to_string(),
            title: format!("นัดชมบ้าน: {}", r.property_name),
            date: r.preferred_date.format("%Y-%m-%d").to_string(),
            time_label: r.preferred_time.unwrap_or_else(|| "10:00".to_string()),
            status: r.appointment_status,
            property_id: Some(r.property_id),
            property_name: Some(r.property_name),
            counterparty_name: r.counterparty_name,
            note: r.message,
        });
    }

    // 2. Interactive viewing cards from chat_messages
    #[derive(FromRow)]
    struct ChatCalRow {
        id: Uuid,
        property_id: Uuid,
        property_name: String,
        counterparty_name: String,
        viewing_date: Option<String>,
        viewing_time: Option<String>,
        status: Option<String>,
        note: Option<String>,
    }
    let chat_rows: Vec<ChatCalRow> = sqlx::query_as(
        r#"
        SELECT m.id, cr.property_id, p.name AS property_name,
               CASE WHEN cr.seller_id = $1 THEN buyer.display_name ELSE seller.display_name END AS counterparty_name,
               m.metadata->>'viewing_date' AS viewing_date,
               m.metadata->>'viewing_time' AS viewing_time,
               m.metadata->>'status' AS status,
               m.metadata->>'note' AS note
        FROM chat_messages m
        JOIN chat_rooms cr ON cr.id = m.room_id
        JOIN properties p ON p.id = cr.property_id
        JOIN users buyer ON buyer.id = cr.buyer_id
        JOIN users seller ON seller.id = cr.seller_id
        WHERE m.message_type = 'viewing_card'
          AND (cr.seller_id = $1 OR cr.buyer_id = $1)
          AND m.metadata->>'viewing_date' IS NOT NULL
        ORDER BY m.metadata->>'viewing_date' ASC
        LIMIT 100
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    for r in chat_rows {
        let Some(date) = r.viewing_date.filter(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok())
        else {
            continue;
        };
        events.push(CalendarEventDto {
            id: format!("vc-{}", r.id),
            source: "chat_viewing_card".to_string(),
            title: format!("นัดเข้าชม (แชท): {}", r.property_name),
            date,
            time_label: r.viewing_time.unwrap_or_else(|| "13:00".to_string()),
            status: r.status.unwrap_or_else(|| "pending".to_string()),
            property_id: Some(r.property_id),
            property_name: Some(r.property_name),
            counterparty_name: r.counterparty_name,
            note: r.note.unwrap_or_default(),
        });
    }

    // 3. Lead follow-up reminders
    #[derive(FromRow)]
    struct LeadCalRow {
        id: Uuid,
        property_id: Option<Uuid>,
        property_name: Option<String>,
        contact_name: String,
        stage: String,
        notes: String,
        next_follow_up: NaiveDate,
    }
    let lead_rows: Vec<LeadCalRow> = sqlx::query_as(
        r#"
        SELECT l.id, l.property_id, p.name AS property_name,
               l.contact_name, l.stage, l.notes, l.next_follow_up
        FROM agent_leads l
        LEFT JOIN properties p ON p.id = l.property_id
        WHERE l.owner_id = $1 AND l.next_follow_up IS NOT NULL
        ORDER BY l.next_follow_up ASC
        LIMIT 100
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    for r in lead_rows {
        events.push(CalendarEventDto {
            id: format!("lead-{}", r.id),
            source: "lead_follow_up".to_string(),
            title: format!("ติดตามลูกค้า: {}", r.contact_name),
            date: r.next_follow_up.format("%Y-%m-%d").to_string(),
            time_label: "10:00".to_string(),
            status: r.stage,
            property_id: r.property_id,
            property_name: r.property_name,
            counterparty_name: r.contact_name,
            note: r.notes,
        });
    }

    events.sort_by(|a, b| a.date.cmp(&b.date).then(a.time_label.cmp(&b.time_label)));
    Ok(events)
}

pub fn escape_ics_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\r' | '\n' => out.push(' '),
            c if c.is_control() => {}
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            c => out.push(c),
        }
    }
    out
}

fn parse_start_hour_min(label: &str) -> (u32, u32) {
    let trimmed = label.trim();
    if let Some(first_part) = trimmed.split(['-', ' ']).next() {
        if let Ok(t) = NaiveTime::parse_from_str(first_part.trim(), "%H:%M") {
            return (chrono::Timelike::hour(&t), chrono::Timelike::minute(&t));
        }
    }
    (10, 0)
}

pub fn build_ics_calendar(events: &[CalendarEventDto]) -> String {
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//BF-property//Viewing Calendar v2.5//EN".to_string(),
        "CALSCALE:GREGORIAN".to_string(),
        "METHOD:PUBLISH".to_string(),
        "X-WR-CALNAME:BF-property Viewing Calendar".to_string(),
    ];

    let stamp = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();

    for ev in events {
        let Ok(date) = NaiveDate::parse_from_str(&ev.date, "%Y-%m-%d") else {
            continue;
        };
        let (h, m) = parse_start_hour_min(&ev.time_label);
        let end_h = (h + 1).min(23);
        let dt_start = format!("{}T{:02}{:02}00", date.format("%Y%m%d"), h, m);
        let dt_end = format!("{}T{:02}{:02}00", date.format("%Y%m%d"), end_h, m);
        let uid = format!("{}@bf-property.local", escape_ics_text(&ev.id));
        let summary = escape_ics_text(&ev.title);
        let desc = escape_ics_text(&format!(
            "Status: {} | Contact: {} | {}",
            ev.status, ev.counterparty_name, ev.note
        ));

        lines.push("BEGIN:VEVENT".to_string());
        lines.push(format!("UID:{uid}"));
        lines.push(format!("DTSTAMP:{stamp}"));
        lines.push(format!("DTSTART:{dt_start}"));
        lines.push(format!("DTEND:{dt_end}"));
        lines.push(format!("SUMMARY:{summary}"));
        lines.push(format!("DESCRIPTION:{desc}"));
        lines.push("END:VEVENT".to_string());
    }

    lines.push("END:VCALENDAR".to_string());
    format!("{}\r\n", lines.join("\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_ics_crlf_and_delimiters() {
        let evil = "Line1\r\nBEGIN:VALARM\nACTION:DISPLAY;foo,bar\\baz";
        let escaped = escape_ics_text(evil);
        assert!(!escaped.contains('\r'));
        assert!(!escaped.contains('\n'));
        assert!(escaped.contains("\\;"));
        assert!(escaped.contains("\\,"));
        assert!(escaped.contains("\\\\"));
    }

    #[test]
    fn builds_valid_crlf_ics_feed() {
        let events = vec![CalendarEventDto {
            id: "vc-1".into(),
            source: "chat_viewing_card".into(),
            title: "นัดชมบ้าน, สุขุมวิท".into(),
            date: "2027-01-09".into(),
            time_label: "13:00 - 14:00".into(),
            status: "confirmed".into(),
            property_id: None,
            property_name: None,
            counterparty_name: "Buyer\r\nINJECTED".into(),
            note: "Meet at lobby".into(),
        }];
        let ics = build_ics_calendar(&events);
        assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(ics.contains("DTSTART:20270109T130000\r\n"));
        assert!(ics.contains("DTEND:20270109T140000\r\n"));
        assert!(ics.contains("SUMMARY:นัดชมบ้าน\\, สุขุมวิท\r\n"));
        assert!(!ics.contains("\r\nINJECTED"));
        assert!(ics.ends_with("END:VCALENDAR\r\n"));
    }
}
