//! Keeps the accounts of staff from BF-HRM the way BF-HRM has them.

use crate::config::Config;
use crate::dto::auth::AuthResponse;
use crate::error::{AppError, AppResult};
use crate::models::role;
use crate::services::hrm_client::{HrmClient, Person};
use crate::services::role_service::apply_role;
use crate::services::{audit_service, auth_service};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use std::collections::HashMap;
use std::time::Duration;
use uuid::Uuid;

const SYNC_EVERY: Duration = Duration::from_secs(30);

fn role_here(person: &Person) -> AppResult<&'static str> {
    match person.role.as_str() {
        "ADMIN" => Ok(role::ADMIN),
        "MODERATOR" => Ok(role::MODERATOR),
        other => Err(AppError::Internal(format!("Unknown role from BF-HRM: {other}"))),
    }
}

pub async fn sign_in(
    pool: &PgPool,
    config: &Config,
    hrm: &HrmClient,
    ticket: &str,
) -> AppResult<AuthResponse> {
    let person = hrm.redeem(ticket).await?;
    let mut tx = pool.begin().await?;
    let known: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE hrm_employee_id = $1")
        .bind(person.employee_id)
        .fetch_optional(&mut *tx)
        .await?;
    let id = match known {
        Some(id) => id,
        None => create(&mut tx, &person).await?,
    };
    update(&mut tx, id, &person).await?;
    tx.commit().await?;
    let session = auth_service::open_session(pool, config, id).await?;
    audit_service::log_security_event(
        pool,
        Some(id),
        Some(&session.user.email),
        "login_success",
        Some("user"),
        Some(&id.to_string()),
        json!({ "by": "bf-hrm" }),
    )
    .await;
    Ok(session)
}

/// Never takes over an account that is already here: anyone can register with any address.
async fn create(conn: &mut PgConnection, person: &Person) -> AppResult<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO users (email, password_hash, display_name, email_verified_at, hrm_employee_id, hrm_session_version)
         VALUES (LOWER($1), '!', $2, NOW(), $3, $4) ON CONFLICT (email) DO NOTHING RETURNING id",
    )
    .bind(&person.email)
    .bind(&person.full_name)
    .bind(person.employee_id)
    .bind(person.session_version)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| {
        AppError::Conflict(
            "An account with this email is already here. An admin has to link it to BF-HRM first.".to_string(),
        )
    })
}

/// Copies what BF-HRM says. A new session version signs the person out here too.
async fn update(conn: &mut PgConnection, id: Uuid, person: &Person) -> AppResult<()> {
    let role = role_here(person)?;
    let (old_role, old_version): (String, i32) =
        sqlx::query_as("SELECT role, hrm_session_version FROM users WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    if old_role != role {
        apply_role(conn, id, role).await?;
    }
    if old_version != person.session_version {
        end_sessions(conn, id).await?;
    }
    sqlx::query(
        "UPDATE users SET display_name = $2, hrm_session_version = $3,
             email = CASE WHEN EXISTS (SELECT 1 FROM users o WHERE o.email = LOWER($4) AND o.id <> $1)
                          THEN email ELSE LOWER($4) END
         WHERE id = $1 AND (display_name, hrm_session_version, email) IS DISTINCT FROM ($2, $3, LOWER($4))",
    )
    .bind(id)
    .bind(&person.full_name)
    .bind(person.session_version)
    .bind(&person.email)
    .execute(conn)
    .await?;
    Ok(())
}

async fn end_sessions(conn: &mut PgConnection, id: Uuid) -> AppResult<()> {
    sqlx::query("UPDATE users SET token_version = token_version + 1 WHERE id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Gives an account from before BF-HRM to the person with the same email, so its history stays with them.
pub async fn link(
    pool: &PgPool,
    hrm: &HrmClient,
    admin_id: Uuid,
    admin_email: &str,
    id: Uuid,
) -> AppResult<()> {
    let people = hrm.people().await?;
    let mut tx = pool.begin().await?;
    // One admin with a password has to stay, for the day BF-HRM is down
    let own: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM users WHERE role = 'admin' AND hrm_employee_id IS NULL ORDER BY id FOR UPDATE",
    )
    .fetch_all(&mut *tx)
    .await?;
    if own == [id] {
        return Err(AppError::BadRequest(
            "This is the last admin with a password of their own. Keep it for when BF-HRM is down.".to_string(),
        ));
    }
    let email: String = sqlx::query_scalar(
        "SELECT email FROM users WHERE id = $1 AND hrm_employee_id IS NULL AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
    let person = people
        .iter()
        .find(|p| p.email.eq_ignore_ascii_case(&email))
        .ok_or_else(|| {
            AppError::NotFound("Nobody in BF-HRM has this email and access to BF-property".to_string())
        })?;
    sqlx::query("UPDATE users SET hrm_employee_id = $2, password_hash = '!' WHERE id = $1")
        .bind(id)
        .bind(person.employee_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| match e.as_database_error().filter(|d| d.is_unique_violation()) {
            Some(_) => AppError::Conflict("This person already has an account here".to_string()),
            None => e.into(),
        })?;
    sqlx::query("DELETE FROM password_reset_tokens WHERE user_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    end_sessions(&mut tx, id).await?;
    update(&mut tx, id, person).await?;
    tx.commit().await?;
    audit_service::log_security_event(
        pool,
        Some(admin_id),
        Some(admin_email),
        "admin_user_linked_to_hrm",
        Some("user"),
        Some(&id.to_string()),
        json!({ "target_email": email }),
    )
    .await;
    Ok(())
}

/// While BF-HRM does not answer nothing changes, so people who are signed in can go on working.
pub async fn sync(pool: &PgPool, hrm: &HrmClient) -> AppResult<()> {
    let people: HashMap<Uuid, Person> =
        hrm.people().await?.into_iter().map(|p| (p.employee_id, p)).collect();
    let linked: Vec<(Uuid, Uuid, String)> =
        sqlx::query_as("SELECT id, hrm_employee_id, role FROM users WHERE hrm_employee_id IS NOT NULL")
            .fetch_all(pool)
            .await?;
    for (id, employee_id, old_role) in linked {
        let mut tx = pool.begin().await?;
        let done = match people.get(&employee_id) {
            Some(person) => update(&mut tx, id, person).await,
            None if old_role != role::MEMBER => {
                tracing::info!(user = %id, "BF-HRM took the access of a staff account away");
                apply_role(&mut tx, id, role::MEMBER).await
            }
            None => Ok(()),
        };
        match done {
            Ok(()) => tx.commit().await?,
            // The others still need theirs
            Err(e) => tracing::warn!(user = %id, error = %e, "Could not update an account from BF-HRM"),
        }
    }
    Ok(())
}

pub fn start_sync(pool: PgPool, hrm: HrmClient) {
    if !hrm.is_enabled() {
        return;
    }
    tokio::spawn(async move {
        loop {
            if let Err(e) = sync(&pool, &hrm).await {
                tracing::warn!(error = %e, "Could not read the staff list of BF-HRM");
            }
            tokio::time::sleep(SYNC_EVERY).await;
        }
    });
}
