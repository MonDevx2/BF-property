use crate::dto::admin::AdminUserItem;
use crate::dto::agency::{CreateRoleApplicationRequest, DecideRoleApplicationRequest};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::agency::{AdminRoleApplicationItem, RoleApplication};
use crate::models::role;
use crate::services::notice::Notice;
use crate::services::{audit_service, notification_service};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub async fn fetch_user_item(pool: &PgPool, id: Uuid) -> AppResult<AdminUserItem> {
    sqlx::query_as(
        r#"
        SELECT u.id, u.email, u.display_name, u.phone, u.role, u.is_verified_agent,
               u.email_verified_at, u.last_sign_in_at, u.created_at, u.suspended_until,
               u.suspension_reason, u.license_no, u.hrm_employee_id IS NOT NULL AS is_hrm,
               (SELECT COUNT(*) FROM properties p WHERE p.owner_id = u.id) AS listing_count
        FROM users u WHERE u.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))
}

/// The only place that changes a role, so that the badge, the team and the sessions follow it.
pub(crate) async fn apply_role(conn: &mut PgConnection, user_id: Uuid, new_role: &str) -> AppResult<()> {
    let old_role: String =
        sqlx::query_scalar("SELECT role FROM users WHERE id = $1 FOR UPDATE")
            .bind(user_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    sqlx::query(
        r#"
        UPDATE users
        SET role = $1,
            is_verified_agent = CASE
                WHEN $1 IN ('agent', 'agency_owner') THEN TRUE
                WHEN $1 = 'user' THEN FALSE
                ELSE is_verified_agent
            END
        WHERE id = $2
        "#,
    )
    .bind(new_role)
    .bind(user_id)
    .execute(&mut *conn)
    .await?;

    // Losing staff rights ends every open session
    if role::is_staff(&old_role) && old_role != new_role && new_role != role::ADMIN {
        sqlx::query("UPDATE users SET token_version = token_version + 1 WHERE id = $1")
            .bind(user_id)
            .execute(&mut *conn)
            .await?;
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    }

    // Only agents are members of someone's team
    if new_role != role::AGENT {
        sqlx::query("DELETE FROM agency_members WHERE user_id = $1")
            .bind(user_id)
            .execute(&mut *conn)
            .await?;
    }
    // An owner who loses the role keeps the agency row, so the team is back if the role returns
    if new_role == role::AGENCY_OWNER {
        sqlx::query(
            r#"
            INSERT INTO agencies (owner_id, name)
            SELECT id, COALESCE(NULLIF(TRIM(agency_name), ''), display_name) FROM users WHERE id = $1
            ON CONFLICT (owner_id) DO NOTHING
            "#,
        )
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

pub async fn update_user_role(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    target_user_id: Uuid,
    new_role: &str,
) -> AppResult<AdminUserItem> {
    let normalized = new_role.trim().to_ascii_lowercase();
    if !role::ALL.contains(&normalized.as_str()) {
        return Err(AppError::Validation(
            format!("role must be one of: {}", role::ALL.join(", ")),
            None,
        ));
    }
    if admin_id == target_user_id && normalized != role::ADMIN {
        return Err(AppError::BadRequest(
            "You cannot remove your own admin role".to_string(),
        ));
    }

    let mut tx = pool.begin().await?;
    let from_hrm: Option<bool> =
        sqlx::query_scalar("SELECT hrm_employee_id IS NOT NULL FROM users WHERE id = $1")
            .bind(target_user_id)
            .fetch_optional(&mut *tx)
            .await?;
    if from_hrm == Some(true) {
        return Err(AppError::Conflict(
            "BF-HRM decides the role of this account. Change it there.".to_string(),
        ));
    }
    apply_role(&mut tx, target_user_id, &normalized).await?;
    tx.commit().await?;

    let item = fetch_user_item(pool, target_user_id).await?;
    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_user_role_updated",
        Some("user"),
        Some(&target_user_id.to_string()),
        json!({ "new_role": normalized, "target_email": item.email }),
    )
    .await;
    Ok(item)
}

/// Gives a registered account the admin role from the server's command line. A new server starts
/// without demo accounts, so nobody could approve the first listing otherwise.
pub async fn make_admin(pool: &PgPool, email: &str) -> AppResult<()> {
    let email = email.trim().to_ascii_lowercase();
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| {
            AppError::NotFound(format!("No account uses {email}. Register it on the web first"))
        })?;
    apply_role(&mut tx, id, role::ADMIN).await?;
    tx.commit().await?;
    audit_service::log_security_event(
        pool,
        None,
        None,
        "admin_role_from_command_line",
        Some("user"),
        Some(&id.to_string()),
        json!({ "target_email": email }),
    )
    .await;
    Ok(())
}

/// The badge and the agent role go together. Staff keep their role and only get the badge.
pub async fn set_agent_verified(
    pool: &PgPool,
    admin_id: Uuid,
    admin_email: &str,
    target_user_id: Uuid,
    is_verified_agent: bool,
) -> AppResult<AdminUserItem> {
    let mut tx = pool.begin().await?;
    let current: String = sqlx::query_scalar("SELECT role FROM users WHERE id = $1 FOR UPDATE")
        .bind(target_user_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
    match (current.as_str(), is_verified_agent) {
        (role::MEMBER, true) => apply_role(&mut tx, target_user_id, role::AGENT).await?,
        (role::AGENT | role::AGENCY_OWNER, false) => {
            apply_role(&mut tx, target_user_id, role::MEMBER).await?
        }
        _ => {
            sqlx::query("UPDATE users SET is_verified_agent = $1 WHERE id = $2")
                .bind(is_verified_agent)
                .bind(target_user_id)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;

    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_agent_verified_toggled",
        Some("user"),
        Some(&target_user_id.to_string()),
        json!({ "is_verified_agent": is_verified_agent }),
    )
    .await;
    fetch_user_item(pool, target_user_id).await
}

const APPLICATION_COLUMNS: &str =
    "id, user_id, requested_role, license_no, agency_name, note, status, admin_note, decided_at, created_at";

pub async fn apply(
    pool: &PgPool,
    user: &AuthUser,
    req: CreateRoleApplicationRequest,
) -> AppResult<RoleApplication> {
    let requested = req.requested_role.trim().to_ascii_lowercase();
    let allowed = matches!(
        (user.role.as_str(), requested.as_str()),
        (role::MEMBER, role::AGENT | role::AGENCY_OWNER) | (role::AGENT, role::AGENCY_OWNER)
    );
    if !allowed {
        return Err(AppError::BadRequest(
            "Your account cannot apply for this role".to_string(),
        ));
    }
    if !user.email_verified {
        return Err(AppError::BadRequest(
            "Verify your email before you apply".to_string(),
        ));
    }
    let license_no = req.license_no.trim();
    let agency_name = req.agency_name.as_deref().unwrap_or("").trim();
    if license_no.is_empty() || (requested == role::AGENCY_OWNER && agency_name.is_empty()) {
        return Err(AppError::Validation(
            "A license number is required, and an agency name for an agency owner".to_string(),
            None,
        ));
    }

    let sql = format!(
        r#"
        INSERT INTO role_applications (user_id, requested_role, license_no, agency_name, note)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (user_id) WHERE status = 'pending' DO NOTHING
        RETURNING {APPLICATION_COLUMNS}
        "#
    );
    let item: Option<RoleApplication> = sqlx::query_as(&sql)
        .bind(user.id)
        .bind(&requested)
        .bind(license_no)
        .bind(agency_name)
        .bind(req.note.as_deref().unwrap_or("").trim())
        .fetch_optional(pool)
        .await?;
    item.ok_or_else(|| {
        AppError::Conflict("Your earlier application is still being checked".to_string())
    })
}

pub async fn latest_application(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Option<RoleApplication>> {
    let sql = format!(
        "SELECT {APPLICATION_COLUMNS} FROM role_applications WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1"
    );
    Ok(sqlx::query_as(&sql)
        .bind(user_id)
        .fetch_optional(pool)
        .await?)
}

pub async fn list_applications(pool: &PgPool) -> AppResult<Vec<AdminRoleApplicationItem>> {
    Ok(sqlx::query_as(
        r#"
        SELECT a.id, a.user_id, u.display_name, u.email, u.phone, u.role AS current_role,
               a.requested_role, a.license_no, a.agency_name, a.note, a.status, a.admin_note,
               a.created_at, a.decided_at
        FROM role_applications a
        JOIN users u ON u.id = a.user_id
        ORDER BY (a.status = 'pending') DESC, a.created_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(pool)
    .await?)
}

pub async fn decide_application(
    pool: &PgPool,
    admin: &AuthUser,
    id: Uuid,
    req: DecideRoleApplicationRequest,
) -> AppResult<()> {
    let note = req
        .admin_note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if !req.approve && note.is_none() {
        return Err(AppError::Validation(
            "Tell the applicant why it was turned down".to_string(),
            None,
        ));
    }

    let mut tx = pool.begin().await?;
    let decided: Option<(Uuid, String, String, String)> = sqlx::query_as(
        r#"
        UPDATE role_applications
        SET status = CASE WHEN $2 THEN 'approved' ELSE 'rejected' END,
            admin_note = $3, decided_by = $4, decided_at = NOW()
        WHERE id = $1 AND status = 'pending'
        RETURNING user_id, requested_role, license_no, agency_name
        "#,
    )
    .bind(id)
    .bind(req.approve)
    .bind(note)
    .bind(admin.id)
    .fetch_optional(&mut *tx)
    .await?;
    let (user_id, requested_role, license_no, agency_name) = decided.ok_or_else(|| {
        AppError::Conflict("This application was already decided".to_string())
    })?;

    if req.approve {
        let current: String = sqlx::query_scalar("SELECT role FROM users WHERE id = $1 FOR UPDATE")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
        // The role may have changed since they applied; an approval never lowers it
        if !matches!(current.as_str(), role::MEMBER | role::AGENT) {
            return Err(AppError::Conflict(
                "This account already has another role".to_string(),
            ));
        }
        sqlx::query(
            r#"
            UPDATE users SET license_no = $1,
                             agency_name = COALESCE(NULLIF($2, ''), agency_name)
            WHERE id = $3
            "#,
        )
        .bind(&license_no)
        .bind(&agency_name)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
        apply_role(&mut tx, user_id, &requested_role).await?;
    }
    tx.commit().await?;

    let notice = Notice::RoleDecided {
        approved: req.approve,
        note,
    };
    notification_service::notify_or_log(pool, user_id, &notice).await;
    audit_service::log_security_event(
        pool,
        Some(admin.id),
        Some(&admin.email),
        "role_application_decided",
        Some("user"),
        Some(&user_id.to_string()),
        json!({ "approved": req.approve, "requested_role": requested_role }),
    )
    .await;
    Ok(())
}
