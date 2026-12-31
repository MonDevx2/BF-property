use chrono::NaiveDate;
use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreateInquiryRequest {
    #[validate(length(min = 2, max = 120, message = "Name must be 2-120 characters"))]
    pub name: String,
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
    #[validate(length(min = 6, max = 30, message = "Phone must be 6-30 characters"))]
    pub phone: String,
    #[validate(length(max = 2000))]
    pub message: Option<String>,
    pub preferred_date: Option<NaiveDate>,
    #[validate(length(max = 40))]
    pub preferred_time: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreateInquiryReplyRequest {
    #[validate(length(min = 1, max = 2000, message = "Message must be 1-2000 characters"))]
    pub message: String,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateAppointmentStatusRequest {
    #[validate(length(min = 1, max = 20))]
    pub appointment_status: String,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct SubscribeRequest {
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
    /// th, en or zh. Thai when left out.
    #[serde(default)]
    pub locale: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct NewsletterLinkRequest {
    #[validate(length(min = 1, max = 200))]
    pub token: String,
}
