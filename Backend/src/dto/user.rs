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
}
