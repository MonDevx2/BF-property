use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelProfile {
    pub name: String,
    pub address: String,
    pub province: String,
    pub phone: String,
    pub latitude: f64,
    pub longitude: f64,
    pub check_in_time: String,
    pub check_out_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelTerms {
    pub deposit_percent: i32,
    pub hold_hours: i32,
    pub free_cancel_days: i32,
    pub late_cancel_fee_percent: i32,
    pub no_show_fee_percent: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelRoomType {
    pub id: i64,
    pub name: String,
    pub name_en: Option<String>,
    pub description: Option<String>,
    pub base_price: f64,
    pub max_adults: i32,
    pub max_children: i32,
    pub size_sqm: i32,
    pub bed_type: Option<String>,
    pub photo_url: Option<String>,
    #[serde(default)]
    pub amenities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelInfo {
    pub hotel: HotelProfile,
    pub terms: HotelTerms,
    pub room_types: Vec<HotelRoomType>,
}

/// One room type that is free for the whole stay, with the price for that stay.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelOffer {
    pub room_type: HotelRoomType,
    pub nights: i32,
    pub available_rooms: i64,
    pub average_nightly_rate: f64,
    pub tax_amount: f64,
    pub total_amount: f64,
    pub deposit_amount: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct HotelPayment {
    pub amount: f64,
    /// PENDING while the hotel checks the slip, then COMPLETED or FAILED.
    pub status: String,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct HotelRefund {
    pub amount: f64,
    /// PENDING, COMPLETED or REJECTED.
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct HotelReservation {
    pub confirmation_code: String,
    pub partner_reference: String,
    /// PENDING, CONFIRMED, CHECKED_IN, CHECKED_OUT, CANCELLED or NO_SHOW.
    pub status: String,
    pub room_type_id: i64,
    pub room_type_name: String,
    pub room_type_name_en: Option<String>,
    pub check_in_date: NaiveDate,
    pub check_out_date: NaiveDate,
    pub nights: i32,
    pub adults: i32,
    pub children: i32,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub refunded_amount: f64,
    pub balance_due: f64,
    pub deposit_due: f64,
    pub deposit_due_at: Option<DateTime<Utc>>,
    pub free_cancel_until: Option<NaiveDate>,
    pub late_cancel_fee_percent: i32,
    pub no_show_fee_percent: i32,
    /// The guest can still cancel by themselves.
    pub cancellable: bool,
    pub close_reason: Option<String>,
    pub payments: Vec<HotelPayment>,
    pub refunds: Vec<HotelRefund>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelBooking {
    pub id: Uuid,
    /// SENDING until the hotel answers, FAILED when it never received the booking, then the hotel's own status.
    pub status: String,
    pub check_in_date: NaiveDate,
    pub check_out_date: NaiveDate,
    /// Absent while the status is SENDING or FAILED.
    pub reservation: Option<HotelReservation>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelPromptPayQr {
    pub confirmation_code: String,
    pub prompt_pay_id: String,
    pub merchant_name: String,
    /// The deposit while one is owed, the balance after that.
    pub amount: f64,
    /// The text to draw as a QR code.
    pub payload: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HotelCancellationQuote {
    pub cancellable: bool,
    pub paid: f64,
    pub fee: f64,
    pub refund: f64,
    pub pending_slips: i64,
}
