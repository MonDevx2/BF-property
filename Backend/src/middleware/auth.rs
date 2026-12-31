use crate::error::AppError;
use crate::models::role;
use crate::utils::jwt::verify_access_token;
use crate::AppState;
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub role: String,
    pub email_verified: bool,
}

#[derive(Debug, Clone)]
pub struct OptionalAuthUser(pub Option<AuthUser>);

fn extract_bearer_token(parts: &Parts) -> Option<&str> {
    let header = parts.headers.get(AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = header.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("bearer") && !token.trim().is_empty() {
        Some(token.trim())
    } else {
        None
    }
}

async fn load_live_user(state: &AppState, id: Uuid, claimed_tv: i32) -> Result<AuthUser, AppError> {
    let row: Option<(String, String, i32, bool)> = sqlx::query_as(
        "SELECT email, role, token_version, (email_verified_at IS NOT NULL) FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| AppError::Internal("Authentication lookup failed".to_string()))?;

    let (email, role, db_tv, email_verified) =
        row.ok_or_else(|| AppError::Unauthorized("Account no longer exists".to_string()))?;

    if db_tv != claimed_tv {
        return Err(AppError::Unauthorized(
            "Session has been revoked; please sign in again".to_string(),
        ));
    }

    Ok(AuthUser {
        id,
        email,
        role,
        email_verified,
    })
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_bearer_token(parts).ok_or_else(|| {
            AppError::Unauthorized("Authorization Bearer token required".to_string())
        })?;
        let claims = verify_access_token(token, &state.config.jwt_secret)?;
        let id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthorized("Invalid user identifier in token".to_string()))?;
        load_live_user(state, id, claims.tv).await
    }
}

impl FromRequestParts<AppState> for OptionalAuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(token) = extract_bearer_token(parts) else {
            return Ok(Self(None));
        };
        let Ok(claims) = verify_access_token(token, &state.config.jwt_secret) else {
            return Ok(Self(None));
        };
        let Ok(id) = Uuid::parse_str(&claims.sub) else {
            return Ok(Self(None));
        };
        match load_live_user(state, id, claims.tv).await {
            Ok(user) => Ok(Self(Some(user))),
            Err(_) => Ok(Self(None)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUser);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if user.role != role::ADMIN {
            return Err(AppError::Forbidden("Admin access required".to_string()));
        }
        Ok(Self(user))
    }
}

/// Moderators and admins: they review listings and reports.
#[derive(Debug, Clone)]
pub struct StaffUser(pub AuthUser);

impl FromRequestParts<AppState> for StaffUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !role::is_staff(&user.role) {
            return Err(AppError::Forbidden("Moderator access required".to_string()));
        }
        Ok(Self(user))
    }
}
