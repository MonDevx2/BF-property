use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateProfileRequest {
    #[validate(length(min = 2, max = 100, message = "Display name must be 2-100 characters"))]
    pub display_name: String,
    #[validate(length(max = 30, message = "Phone number is too long"))]
    pub phone: Option<String>,
    #[validate(range(min = 1, max = 3, message = "Gender must be 1, 2, or 3"))]
    pub gender: Option<i16>,
    /// ISO date string formatted as YYYY-MM-DD
    pub birthday: Option<String>,
    #[validate(length(max = 1000, message = "Bio must be at most 1000 characters"))]
    pub bio: Option<String>,
    #[validate(length(max = 120, message = "Agency name must be at most 120 characters"))]
    pub agency_name: Option<String>,
    #[validate(length(max = 80, message = "License number must be at most 80 characters"))]
    pub license_no: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateLocaleRequest {
    /// th, en or zh: the language of mails and push alerts
    pub locale: String,
}
