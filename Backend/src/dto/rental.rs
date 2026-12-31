use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

/// A new contract, or all of its terms again when they change
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct SaveRentalRequest {
    /// One of the owner's own listings
    pub property_id: Option<Uuid>,
    #[validate(length(min = 1, max = 120, message = "Room must be 1-120 characters"))]
    pub room: String,
    #[validate(length(min = 1, max = 120, message = "Tenant name must be 1-120 characters"))]
    pub tenant_name: String,
    #[serde(default)]
    #[validate(length(max = 30, message = "Phone must be at most 30 characters"))]
    pub tenant_phone: String,
    /// Baht a month
    #[validate(range(min = 1, max = 10_000_000, message = "Rent must be 1-10,000,000"))]
    pub rent: i32,
    #[serde(default)]
    #[validate(range(min = 0, max = 50_000_000, message = "Deposit must be 0-50,000,000"))]
    pub deposit: i32,
    /// Satang for one unit. Absent when the tenant does not pay water by the owner's meter
    #[validate(range(min = 1, max = 100_000, message = "Water rate must be 1-100,000 satang"))]
    pub water_rate: Option<i32>,
    /// Satang for one unit. Absent when the tenant does not pay electricity by the owner's meter
    #[validate(range(min = 1, max = 100_000, message = "Electricity rate must be 1-100,000 satang"))]
    pub power_rate: Option<i32>,
    #[serde(default)]
    #[validate(range(min = 0, max = 99_999_999, message = "Meter must be 0-99,999,999"))]
    pub water_start: i32,
    #[serde(default)]
    #[validate(range(min = 0, max = 99_999_999, message = "Meter must be 0-99,999,999"))]
    pub power_start: i32,
    /// The day of the month on which the bill is written
    #[validate(range(min = 1, max = 28, message = "Bill day must be 1-28"))]
    pub bill_day: i16,
    #[validate(range(min = 1, max = 28, message = "Days to pay must be 1-28"))]
    pub days_to_pay: i16,
    /// Where the tenant pays: a mobile number, an ID or tax number, or an e-wallet
    #[validate(length(max = 30, message = "PromptPay ID must be at most 30 characters"))]
    pub promptpay_id: String,
    pub starts_on: NaiveDate,
    /// Absent for a contract without an end
    pub ends_on: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct Rental {
    pub id: Uuid,
    #[serde(skip)]
    pub owner_id: Uuid,
    #[serde(skip)]
    pub tenant_id: Option<Uuid>,
    /// Whether the reader is the owner. If not, they are the tenant
    pub is_owner: bool,
    /// The tenant opened the invitation and sees the bills in their own account
    pub tenant_joined: bool,
    /// An invitation that was not opened yet works until then
    pub invite_until: Option<DateTime<Utc>>,
    pub property_id: Option<Uuid>,
    pub property_slug: Option<String>,
    pub room: String,
    pub owner_name: String,
    pub tenant_name: String,
    pub tenant_phone: String,
    pub rent: i32,
    pub deposit: i32,
    pub water_rate: Option<i32>,
    pub power_rate: Option<i32>,
    pub water_start: i32,
    pub power_start: i32,
    pub bill_day: i16,
    pub days_to_pay: i16,
    pub promptpay_id: String,
    pub starts_on: NaiveDate,
    pub ends_on: Option<NaiveDate>,
    pub next_bill_on: NaiveDate,
    pub ended_on: Option<NaiveDate>,
    pub deposit_returned: Option<i32>,
    pub end_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct BillExtra {
    #[validate(length(min = 1, max = 80, message = "Label must be 1-80 characters"))]
    pub label: String,
    /// Baht. Below zero for a discount
    #[validate(range(min = -10_000_000, max = 10_000_000, message = "Amount is too large"))]
    pub amount: i32,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct RentalBill {
    pub id: Uuid,
    pub rental_id: Uuid,
    /// The first day of the month
    pub month: NaiveDate,
    pub rent: i32,
    pub water_from: Option<i32>,
    pub water_to: Option<i32>,
    pub water_rate: Option<i32>,
    pub water_amount: i32,
    pub power_from: Option<i32>,
    pub power_to: Option<i32>,
    pub power_rate: Option<i32>,
    pub power_amount: i32,
    #[schema(value_type = Vec<BillExtra>)]
    pub extras: Json<Vec<BillExtra>>,
    pub total: i32,
    /// draft (waits for the meters, only the owner sees it), waiting (for the slip), checking,
    /// rejected (send another slip), paid or cancelled
    pub status: String,
    pub due_on: NaiveDate,
    pub issued_at: Option<DateTime<Utc>>,
    pub has_slip: bool,
    pub slip_at: Option<DateTime<Utc>>,
    /// Why the owner turned the slip down
    pub note: Option<String>,
    pub paid_at: Option<DateTime<Utc>>,
    /// slip, cash or transfer
    pub paid_how: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RentalItem {
    #[serde(flatten)]
    pub rental: Rental,
    /// The oldest bill that still needs someone
    pub open_bill: Option<RentalBill>,
    pub open_repairs: i64,
}

/// What an owner's bills of this month come to, in baht
#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct RentalMonth {
    pub billed: i64,
    pub received: i64,
    /// From every month: past the day and still not paid
    pub late: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RentalList {
    pub items: Vec<RentalItem>,
    pub this_month: RentalMonth,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct RentalFile {
    pub id: Uuid,
    pub name: String,
    pub mime: String,
    pub size: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct RentalRepair {
    pub id: Uuid,
    pub rental_id: Uuid,
    pub by_owner: bool,
    pub title: String,
    pub detail: String,
    /// new, planned, done or cancelled
    pub status: String,
    pub visit_on: Option<NaiveDate>,
    pub answer: String,
    pub photos: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RentalDetail {
    pub rental: Rental,
    pub bills: Vec<RentalBill>,
    pub repairs: Vec<RentalRepair>,
    pub files: Vec<RentalFile>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RentalInvite {
    /// The secret part of the link. It is shown once and works once
    pub code: String,
    pub until: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct InviteCodeRequest {
    #[validate(length(min = 1, max = 200, message = "Code must be 1-200 characters"))]
    pub code: String,
}

/// What the tenant sees before they accept
#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct InvitePreview {
    pub room: String,
    pub owner_name: String,
    pub tenant_name: String,
    pub rent: i32,
    pub starts_on: NaiveDate,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct EndRentalRequest {
    pub ended_on: NaiveDate,
    #[validate(range(min = 0, max = 50_000_000, message = "Deposit must be 0-50,000,000"))]
    pub deposit_returned: Option<i32>,
    #[validate(length(max = 500, message = "Note must be at most 500 characters"))]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct SaveBillRequest {
    /// Any day of the month. Only read when the bill is new
    pub month: Option<NaiveDate>,
    #[validate(range(min = 0, max = 10_000_000, message = "Rent must be 0-10,000,000"))]
    pub rent: i32,
    /// Absent: what the last bill ended with
    #[validate(range(min = 0, max = 99_999_999, message = "Meter must be 0-99,999,999"))]
    pub water_from: Option<i32>,
    #[validate(range(min = 0, max = 99_999_999, message = "Meter must be 0-99,999,999"))]
    pub water_to: Option<i32>,
    #[validate(range(min = 0, max = 99_999_999, message = "Meter must be 0-99,999,999"))]
    pub power_from: Option<i32>,
    #[validate(range(min = 0, max = 99_999_999, message = "Meter must be 0-99,999,999"))]
    pub power_to: Option<i32>,
    #[serde(default)]
    #[validate(length(max = 10, message = "At most 10 other items"), nested)]
    pub extras: Vec<BillExtra>,
    /// Absent: counted from today by the contract
    pub due_on: Option<NaiveDate>,
    /// Sends it to the tenant. Without it the bill stays a draft
    pub issue: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RentalBillDetail {
    pub bill: RentalBill,
    pub rental: Rental,
    /// The text for the PromptPay QR code, while the bill can be paid
    pub qr_payload: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct DecideBillRequest {
    /// The money arrived
    pub approve: bool,
    /// Needed when the slip is turned down
    #[validate(length(max = 500, message = "Note must be at most 500 characters"))]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct BillPaidRequest {
    /// cash or transfer
    pub how: String,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct AnswerRepairRequest {
    /// planned, done or cancelled
    pub status: String,
    pub visit_on: Option<NaiveDate>,
    #[serde(default)]
    #[validate(length(max = 1000, message = "Answer must be at most 1,000 characters"))]
    pub answer: String,
}

/// The form for a file, for the API document only
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct RentalFileForm {
    /// JPEG, PNG, WebP or PDF, at most 5 MB
    #[schema(value_type = String, format = Binary)]
    file: Vec<u8>,
}

/// The form for a repair, for the API document only
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct RentalRepairForm {
    title: String,
    detail: Option<String>,
    /// Up to 3 pictures of at most 5 MB each
    #[schema(value_type = Vec<String>, format = Binary)]
    photo: Vec<Vec<u8>>,
}
