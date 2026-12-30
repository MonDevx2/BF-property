use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreatePropertyReportRequest {
    #[validate(length(min = 2, max = 60, message = "Reason is required"))]
    pub reason: String,
    #[validate(length(max = 2000))]
    pub details: Option<String>,
    #[validate(email(message = "Invalid reporter email"))]
    pub reporter_email: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateReportStatusRequest {
    #[validate(length(min = 2, max = 30))]
    pub status: String,
    #[validate(length(max = 1000))]
    pub admin_note: Option<String>,
}
