use chrono::NaiveDate;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreateAgentReviewRequest {
    pub property_id: Option<Uuid>,
    #[validate(range(min = 1, max = 5, message = "rating must be between 1 and 5"))]
    pub rating: i16,
    #[validate(length(max = 1000, message = "comment must not exceed 1000 characters"))]
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreateLeadRequest {
    pub property_id: Option<Uuid>,
    pub contact_user_id: Option<Uuid>,
    pub chat_room_id: Option<Uuid>,
    #[validate(length(min = 1, max = 120, message = "contact_name is required (1-120 chars)"))]
    pub contact_name: String,
    #[validate(length(max = 40))]
    pub contact_phone: Option<String>,
    #[validate(length(max = 160))]
    pub contact_email: Option<String>,
    #[validate(length(max = 24))]
    pub stage: Option<String>,
    #[validate(range(min = 0, max = 100_000_000_000i64, message = "budget must be non-negative"))]
    pub budget: Option<i64>,
    #[validate(length(max = 2000))]
    pub notes: Option<String>,
    pub next_follow_up: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateLeadRequest {
    #[validate(length(min = 1, max = 120))]
    pub contact_name: Option<String>,
    #[validate(length(max = 40))]
    pub contact_phone: Option<String>,
    #[validate(length(max = 160))]
    pub contact_email: Option<String>,
    #[validate(length(max = 24))]
    pub stage: Option<String>,
    #[validate(range(min = 0, max = 100_000_000_000i64))]
    pub budget: Option<i64>,
    #[validate(length(max = 2000))]
    pub notes: Option<String>,
    pub next_follow_up: Option<NaiveDate>,
    pub clear_follow_up: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct LeadListQuery {
    pub stage: Option<String>,
}
