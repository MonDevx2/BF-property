use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::agency::{AgencyInvitation, AgencyMember, AgencyResponse, TeamLead};
use crate::models::role;
use crate::services::{audit_service, crm_service, notification_service};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

/// The agency that this user runs. A former owner keeps the row but not the access.
async fn owned_agency(pool: &PgPool, user: &AuthUser) -> AppResult<(Uuid, String)> {
    let row: Option<(Uuid, String)> = if user.role == role::AGENCY_OWNER {
        sqlx::query_as("SELECT id, name FROM agencies WHERE owner_id = $1")
            .bind(user.id)
            .fetch_optional(pool)
            .await?
    } else {
        None
    };
    row.ok_or_else(|| AppError::Forbidden("Agency owner access required".to_string()))
}

pub async fn get_agency(pool: &PgPool, user: &AuthUser) -> AppResult<Option<AgencyResponse>> {
    if user.role == role::AGENCY_OWNER {
        let (id, name) = owned_agency(pool, user).await?;
        let members: Vec<AgencyMember> = sqlx::query_as(
            r#"
            WITH team AS (
                SELECT owner_id AS user_id, TRUE AS is_owner, 'active' AS status, created_at
                FROM agencies WHERE id = $1
                UNION ALL
                SELECT user_id, FALSE, status, created_at FROM agency_members WHERE agency_id = $1
            )
            SELECT t.user_id, u.display_name, u.email, u.photo_url, t.is_owner, t.status,
                   COALESCE(p.live_listings, 0) AS live_listings,
                   COALESCE(p.total_views, 0) AS total_views,
                   COALESCE(i.inquiries, 0) AS inquiries,
                   COALESCE(l.open_leads, 0) AS open_leads,
                   COALESCE(l.closed_leads, 0) AS closed_leads
            FROM team t
            JOIN users u ON u.id = t.user_id
            LEFT JOIN LATERAL (
                SELECT COUNT(*) FILTER (WHERE is_public AND status <> 3) AS live_listings,
                       SUM(view_count)::bigint AS total_views
                FROM properties WHERE owner_id = t.user_id AND t.status = 'active'
            ) p ON TRUE
            LEFT JOIN LATERAL (
                SELECT COUNT(*) AS inquiries FROM contact_inquiries ci
                JOIN properties pr ON pr.id = ci.property_id
                WHERE pr.owner_id = t.user_id AND t.status = 'active'
            ) i ON TRUE
            LEFT JOIN LATERAL (
                SELECT COUNT(*) FILTER (WHERE stage NOT IN ('closed', 'lost')) AS open_leads,
                       COUNT(*) FILTER (WHERE stage = 'closed') AS closed_leads
                FROM agent_leads WHERE owner_id = t.user_id AND t.status = 'active'
            ) l ON TRUE
            ORDER BY t.is_owner DESC, t.created_at
            "#,
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        return Ok(Some(AgencyResponse {
            id,
            name,
            owner_name: members
                .iter()
                .find(|m| m.is_owner)
                .map(|m| m.display_name.clone())
                .unwrap_or_default(),
            is_owner: true,
            members,
        }));
    }

    let row: Option<(Uuid, String, String)> = sqlx::query_as(
        r#"
        SELECT a.id, a.name, o.display_name
        FROM agency_members m
        JOIN agencies a ON a.id = m.agency_id
        JOIN users o ON o.id = a.owner_id
        WHERE m.user_id = $1 AND m.status = 'active'
        "#,
    )
    .bind(user.id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(id, name, owner_name)| AgencyResponse {
        id,
        name,
        owner_name,
        is_owner: false,
        members: vec![],
    }))
}

pub async fn rename(pool: &PgPool, user: &AuthUser, name: &str) -> AppResult<()> {
    let (id, _) = owned_agency(pool, user).await?;
    let name = name.trim();
    if name.chars().count() < 2 {
        return Err(AppError::Validation(
            "Agency name must be 2-120 characters".to_string(),
            None,
        ));
    }
    sqlx::query("UPDATE agencies SET name = $1 WHERE id = $2")
        .bind(name)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn invite(pool: &PgPool, user: &AuthUser, email: &str) -> AppResult<()> {
    let (agency_id, agency_name) = owned_agency(pool, user).await?;
    let target: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE email = $1 AND role = 'agent'")
            .bind(email.trim().to_ascii_lowercase())
            .fetch_optional(pool)
            .await?;
    // The same answer for an unknown email and for a member, so it tells nothing about the account
    let target = target.ok_or_else(|| {
        AppError::NotFound("No verified agent uses this email".to_string())
    })?;
    let res = sqlx::query(
        "INSERT INTO agency_members (agency_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(agency_id)
    .bind(target)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "This agent was already invited".to_string(),
        ));
    }
    let _ = notification_service::create_notification(
        pool,
        target,
        "agency_invitation",
        &format!("Invitation from {agency_name}"),
        &agency_name,
        Some("/agency"),
    )
    .await;
    Ok(())
}

pub async fn list_invitations(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<AgencyInvitation>> {
    Ok(sqlx::query_as(
        r#"
        SELECT a.id AS agency_id, a.name AS agency_name, o.display_name AS owner_name, m.created_at
        FROM agency_members m
        JOIN agencies a ON a.id = m.agency_id
        JOIN users o ON o.id = a.owner_id AND o.role = 'agency_owner'
        WHERE m.user_id = $1 AND m.status = 'invited'
        ORDER BY m.created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?)
}

pub async fn answer_invitation(
    pool: &PgPool,
    user: &AuthUser,
    agency_id: Uuid,
    accept: bool,
) -> AppResult<()> {
    let changed = if accept {
        if user.role != role::AGENT {
            return Err(AppError::Forbidden(
                "Only agents can join an agency".to_string(),
            ));
        }
        let in_team: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM agency_members WHERE user_id = $1 AND status = 'active')",
        )
        .bind(user.id)
        .fetch_one(pool)
        .await?;
        if in_team {
            return Err(AppError::Conflict(
                "Leave your current agency before you join another".to_string(),
            ));
        }
        sqlx::query(
            r#"
            UPDATE agency_members SET status = 'active', joined_at = NOW()
            WHERE agency_id = $1 AND user_id = $2 AND status = 'invited'
            "#,
        )
    } else {
        sqlx::query(
            "DELETE FROM agency_members WHERE agency_id = $1 AND user_id = $2 AND status = 'invited'",
        )
    }
    .bind(agency_id)
    .bind(user.id)
    .execute(pool)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(AppError::NotFound("Invitation not found".to_string()));
    }
    Ok(())
}

/// The owner removes someone, or an agent leaves. Their listings and customers stay with them.
pub async fn remove_member(pool: &PgPool, user: &AuthUser, member_id: Uuid) -> AppResult<()> {
    let res = if member_id == user.id {
        sqlx::query("DELETE FROM agency_members WHERE user_id = $1 AND status = 'active'")
            .bind(user.id)
            .execute(pool)
            .await?
    } else {
        let (agency_id, _) = owned_agency(pool, user).await?;
        sqlx::query("DELETE FROM agency_members WHERE agency_id = $1 AND user_id = $2")
            .bind(agency_id)
            .bind(member_id)
            .execute(pool)
            .await?
    };
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Team member not found".to_string()));
    }
    Ok(())
}

pub async fn list_team_leads(pool: &PgPool, user: &AuthUser) -> AppResult<Vec<TeamLead>> {
    let (agency_id, _) = owned_agency(pool, user).await?;
    crm_service::list_team_leads(pool, agency_id).await
}

pub async fn transfer_lead(
    pool: &PgPool,
    user: &AuthUser,
    lead_id: Uuid,
    to_user_id: Uuid,
) -> AppResult<()> {
    let (agency_id, _) = owned_agency(pool, user).await?;
    // Both ends must be in this team at the moment of the move. The new agent is not part of the
    // old chat, so the link to that room goes.
    let moved: Option<(String, Uuid)> = sqlx::query_as(
        r#"
        WITH team AS (
            SELECT owner_id AS user_id FROM agencies WHERE id = $1
            UNION
            SELECT user_id FROM agency_members WHERE agency_id = $1 AND status = 'active'
        ), target AS (
            SELECT id, owner_id FROM agent_leads
            WHERE id = $2 AND owner_id IN (SELECT user_id FROM team)
            FOR UPDATE
        )
        UPDATE agent_leads l SET owner_id = $3, chat_room_id = NULL
        FROM target
        WHERE l.id = target.id AND $3 IN (SELECT user_id FROM team) AND target.owner_id <> $3
        RETURNING l.contact_name, target.owner_id
        "#,
    )
    .bind(agency_id)
    .bind(lead_id)
    .bind(to_user_id)
    .fetch_optional(pool)
    .await?;
    let (contact_name, from_user_id) = moved.ok_or_else(|| {
        AppError::NotFound("Lead or team member not found in your agency".to_string())
    })?;

    let _ = notification_service::create_notification(
        pool,
        to_user_id,
        "lead_transferred",
        &format!("New customer: {contact_name}"),
        &contact_name,
        Some("/crm"),
    )
    .await;
    audit_service::log_security_event(
        pool,
        Some(user.id),
        Some(&user.email),
        "agency_lead_transferred",
        Some("lead"),
        Some(&lead_id.to_string()),
        json!({ "from": from_user_id, "to": to_user_id }),
    )
    .await;
    Ok(())
}
