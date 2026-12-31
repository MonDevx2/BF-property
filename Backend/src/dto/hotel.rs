use chrono::NaiveDate;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct HotelSearchQuery {
    pub check_in: NaiveDate,
    pub check_out: NaiveDate,
    /// Adults and children together
    #[serde(default = "one")]
    #[validate(range(min = 1, max = 20))]
    pub guests: i32,
}

fn one() -> i32 {
    1
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateHotelBookingRequest {
    /// A new UUID for each booking form. Sending the form again with the same one never books twice.
    pub id: Uuid,
    pub room_type_id: i64,
    pub check_in_date: NaiveDate,
    pub check_out_date: NaiveDate,
    #[validate(range(min = 1, max = 20))]
    pub adults: i32,
    #[serde(default)]
    #[validate(range(min = 0, max = 20))]
    pub children: i32,
    #[validate(length(min = 1, max = 100))]
    pub first_name: String,
    #[validate(length(min = 1, max = 100))]
    pub last_name: String,
    #[validate(email, length(max = 150))]
    pub email: String,
    #[validate(length(min = 9, max = 32))]
    pub phone: String,
    #[validate(length(max = 1000))]
    pub special_requests: Option<String>,
    /// The total the guest saw. The hotel refuses the booking if its price is no longer this one.
    #[validate(range(min = 0.0))]
    pub expected_total: f64,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CancelHotelBookingRequest {
    #[validate(length(max = 250))]
    pub reason: Option<String>,
    /// PromptPay number or bank account for the refund. Needed when there is one.
    #[validate(length(max = 200))]
    pub payout_details: Option<String>,
    /// The refund the guest saw. The hotel refuses if the amount is no longer this one.
    #[validate(range(min = 0.0))]
    pub expected_refund: f64,
}

/// The multipart body for sending a slip, for the API docs only.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct HotelSlipForm {
    pub amount: f64,
    #[schema(value_type = String, format = Binary)]
    pub slip: Vec<u8>,
}
