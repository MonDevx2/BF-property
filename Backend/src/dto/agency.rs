use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreateRoleApplicationRequest {
    /// agent or agency_owner
    #[validate(length(min = 5, max = 20))]
    pub requested_role: String,
    #[validate(length(min = 3, max = 80, message = "License number must be 3-80 characters"))]
    pub license_no: String,
    #[validate(length(max = 120))]
    pub agency_name: Option<String>,
    #[validate(length(max = 1000))]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct DecideRoleApplicationRequest {
    pub approve: bool,
    #[validate(length(max = 1000))]
    pub admin_note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct RenameAgencyRequest {
    #[validate(length(min = 2, max = 120, message = "Agency name must be 2-120 characters"))]
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct InviteAgentRequest {
    #[validate(email(message = "Invalid email"))]
    pub email: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AnswerInvitationRequest {
    pub accept: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TransferLeadRequest {
    pub to_user_id: Uuid,
}
