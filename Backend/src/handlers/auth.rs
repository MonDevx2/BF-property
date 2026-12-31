use crate::dto::auth::{
    AuthResponse, ChangePasswordRequest, DeleteAccountRequest, EmailVerificationResponse,
    ForgotPasswordRequest, HrmLoginRequest,
    LoginRequest, LogoutRequest, RefreshRequest, RegisterRequest, ResetPasswordRequest,
    VerifyEmailRequest,
};
use crate::dto::common::{ApiResponse, MessageResponse};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::{AuthUser, OptionalAuthUser};
use crate::services::hrm_client::HrmClient;
use crate::services::{account_service, auth_service, staff_service};
use crate::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::{Extension, Json};
use validator::Validate;

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered", body = ApiResponse<AuthResponse>),
        (status = 409, description = "Email already exists"),
        (status = 422, description = "Validation error")
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<AuthResponse>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let res = auth_service::register(&state.pool, &state.config, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(res))))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = ApiResponse<AuthResponse>),
        (status = 401, description = "Invalid credentials")
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<ApiResponse<AuthResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let res = auth_service::login(&state.pool, &state.config, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Auth",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "Token refreshed", body = ApiResponse<AuthResponse>),
        (status = 401, description = "Invalid refresh token")
    )
)]
pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> AppResult<Json<ApiResponse<AuthResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let res = auth_service::refresh(&state.pool, &state.config, &req.refresh_token).await?;
    Ok(Json(ApiResponse::new(res)))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    security(("bearer_auth" = [])),
    request_body = Option<LogoutRequest>,
    responses((status = 204, description = "Logged out"))
)]
pub async fn logout(
    State(state): State<AppState>,
    OptionalAuthUser(user): OptionalAuthUser,
    body: Option<Json<LogoutRequest>>,
) -> AppResult<StatusCode> {
    let refresh_token = body.and_then(|Json(b)| b.refresh_token);
    auth_service::logout(&state.pool, user.map(|u| u.id), refresh_token.as_deref()).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/forgot-password",
    tag = "Auth",
    request_body = ForgotPasswordRequest,
    responses((status = 200, description = "Reset instructions sent", body = ApiResponse<MessageResponse>))
)]
pub async fn forgot_password(
    State(state): State<AppState>,
    Json(req): Json<ForgotPasswordRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let dev_token =
        auth_service::forgot_password(&state.pool, &state.config, &state.mailer, &req.email)
            .await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "If the email exists, password reset instructions have been sent.".to_string(),
        reset_token: dev_token,
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/reset-password",
    tag = "Auth",
    request_body = ResetPasswordRequest,
    responses(
        (status = 200, description = "Password reset", body = ApiResponse<MessageResponse>),
        (status = 400, description = "Invalid or expired token")
    )
)]
pub async fn reset_password(
    State(state): State<AppState>,
    Json(req): Json<ResetPasswordRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    auth_service::reset_password(&state.pool, &req.token, &req.new_password).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Password has been reset successfully.".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    put,
    path = "/api/v1/auth/change-password",
    tag = "Auth",
    security(("bearer_auth" = [])),
    request_body = ChangePasswordRequest,
    responses(
        (status = 200, description = "Password updated", body = ApiResponse<MessageResponse>),
        (status = 401, description = "Current password incorrect")
    )
)]
pub async fn change_password(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ChangePasswordRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    auth_service::change_password(
        &state.pool,
        user.id,
        &user.email,
        &req.current_password,
        &req.new_password,
    )
    .await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Password updated successfully.".to_string(),
        reset_token: None,
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/hrm",
    tag = "Auth",
    request_body = HrmLoginRequest,
    responses(
        (status = 200, description = "A staff member signed in with BF-HRM", body = ApiResponse<AuthResponse>),
        (status = 401, description = "The ticket was used before or is too old"),
        (status = 404, description = "BF-HRM is not connected"),
        (status = 409, description = "An account with this email has to be linked first"),
        (status = 503, description = "BF-HRM cannot be reached")
    )
)]
pub async fn login_with_hrm(
    State(state): State<AppState>,
    Extension(hrm): Extension<HrmClient>,
    Json(req): Json<HrmLoginRequest>,
) -> AppResult<Json<ApiResponse<AuthResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let session = staff_service::sign_in(&state.pool, &state.config, &hrm, &req.ticket).await?;
    Ok(Json(ApiResponse::new(session)))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/delete-account",
    tag = "Auth",
    security(("bearer_auth" = [])),
    request_body = DeleteAccountRequest,
    responses(
        (status = 204, description = "The account and its personal data are deleted"),
        (status = 400, description = "Password incorrect"),
        (status = 409, description = "The only admin cannot leave")
    )
)]
pub async fn delete_account(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<DeleteAccountRequest>,
) -> AppResult<StatusCode> {
    req.validate().map_err(AppError::from_validation_errors)?;
    account_service::delete_account(
        &state.pool,
        &state.config.upload_dir,
        &state.mailer,
        user.id,
        &req.password,
    )
    .await?;
    state.chat_hub.disconnect(user.id).await;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/request-email-verification",
    tag = "Auth",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Verification email sent", body = ApiResponse<EmailVerificationResponse>))
)]
pub async fn request_email_verification(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<EmailVerificationResponse>>> {
    let dev_token = auth_service::request_email_verification(
        &state.pool,
        &state.config,
        &state.mailer,
        user.id,
        &user.email,
    )
    .await?;
    Ok(Json(ApiResponse::new(EmailVerificationResponse {
        message: "Verification instructions sent.".to_string(),
        verification_token: dev_token,
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/verify-email",
    tag = "Auth",
    request_body = VerifyEmailRequest,
    responses(
        (status = 200, description = "Email verified", body = ApiResponse<MessageResponse>),
        (status = 400, description = "Invalid or expired verification token")
    )
)]
pub async fn verify_email(
    State(state): State<AppState>,
    Json(req): Json<VerifyEmailRequest>,
) -> AppResult<Json<ApiResponse<MessageResponse>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    auth_service::verify_email(&state.pool, &req.token).await?;
    Ok(Json(ApiResponse::new(MessageResponse {
        message: "Email verified successfully.".to_string(),
        reset_token: None,
    })))
}
