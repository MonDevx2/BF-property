use crate::dto::common::ApiResponse;
use crate::dto::hotel::{
    CancelHotelBookingRequest, CreateHotelBookingRequest, HotelSearchQuery, HotelSlipForm,
};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::hotel::{
    HotelBooking, HotelCancellationQuote, HotelInfo, HotelOffer, HotelPromptPayQr,
};
use crate::services::hotel_booking_service as bookings;
use crate::services::hotel_client::HotelClient;
use crate::utils::upload::slip_data_url;
use crate::AppState;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/v1/hotels",
    tag = "Hotels",
    responses(
        (status = 200, description = "The hotel, its booking terms and its room types", body = ApiResponse<HotelInfo>),
        (status = 404, description = "Hotel booking is turned off"),
        (status = 503, description = "The hotel is not answering")
    )
)]
pub async fn hotel_info(
    Extension(hotel): Extension<HotelClient>,
) -> AppResult<Json<ApiResponse<HotelInfo>>> {
    Ok(Json(ApiResponse::new(hotel.info().await?)))
}

#[utoipa::path(
    get,
    path = "/api/v1/hotels/search",
    tag = "Hotels",
    params(HotelSearchQuery),
    responses(
        (status = 200, description = "Room types that are free for the whole stay, with prices", body = ApiResponse<Vec<HotelOffer>>),
        (status = 503, description = "The hotel is not answering")
    )
)]
pub async fn search_rooms(
    Extension(hotel): Extension<HotelClient>,
    Query(query): Query<HotelSearchQuery>,
) -> AppResult<Json<ApiResponse<Vec<HotelOffer>>>> {
    query.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(hotel.search(&query).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/hotel-bookings",
    tag = "Hotels",
    security(("bearer_auth" = [])),
    request_body = CreateHotelBookingRequest,
    responses(
        (status = 201, description = "Booked. The room is held until the deposit is due", body = ApiResponse<HotelBooking>),
        (status = 403, description = "Too many unpaid hotel bookings"),
        (status = 409, description = "The room is full or its price changed"),
        (status = 503, description = "The hotel did not answer. The booking is sent again when the request repeats with the same id")
    )
)]
pub async fn create_booking(
    State(state): State<AppState>,
    Extension(hotel): Extension<HotelClient>,
    user: AuthUser,
    Json(req): Json<CreateHotelBookingRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<HotelBooking>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let booking = bookings::book(&state.pool, &hotel, user.id, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(booking))))
}

#[utoipa::path(
    get,
    path = "/api/v1/hotel-bookings",
    tag = "Hotels",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Your hotel bookings, newest first", body = ApiResponse<Vec<HotelBooking>>))
)]
pub async fn list_bookings(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ApiResponse<Vec<HotelBooking>>>> {
    let items = bookings::list(&state.pool, user.id).await?;
    Ok(Json(ApiResponse::new(items)))
}

#[utoipa::path(
    get,
    path = "/api/v1/hotel-bookings/{id}",
    tag = "Hotels",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Hotel booking UUID")),
    responses((status = 200, description = "Current state of one booking", body = ApiResponse<HotelBooking>))
)]
pub async fn get_booking(
    State(state): State<AppState>,
    Extension(hotel): Extension<HotelClient>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<HotelBooking>>> {
    let booking = bookings::get(&state.pool, &hotel, &state.mailer, user.id, id).await?;
    Ok(Json(ApiResponse::new(booking)))
}

#[utoipa::path(
    get,
    path = "/api/v1/hotel-bookings/{id}/promptpay-qr",
    tag = "Hotels",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Hotel booking UUID")),
    responses((status = 200, description = "The hotel's PromptPay QR for the deposit, or for the balance after that", body = ApiResponse<HotelPromptPayQr>))
)]
pub async fn booking_qr(
    State(state): State<AppState>,
    Extension(hotel): Extension<HotelClient>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<HotelPromptPayQr>>> {
    let qr = bookings::promptpay_qr(&state.pool, &hotel, user.id, id).await?;
    Ok(Json(ApiResponse::new(qr)))
}

#[utoipa::path(
    post,
    path = "/api/v1/hotel-bookings/{id}/slips",
    tag = "Hotels",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Hotel booking UUID")),
    request_body(content = HotelSlipForm, content_type = "multipart/form-data"),
    responses((status = 200, description = "Slip passed on to the hotel. It is not stored here", body = ApiResponse<HotelBooking>))
)]
pub async fn send_slip(
    State(state): State<AppState>,
    Extension(hotel): Extension<HotelClient>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<HotelBooking>>> {
    let invalid = |e| AppError::BadRequest(format!("Invalid multipart payload: {e}"));
    let mut amount: Option<f64> = None;
    let mut slip = None;
    while let Some(field) = multipart.next_field().await.map_err(invalid)? {
        match field.name() {
            Some("amount") => amount = field.text().await.map_err(invalid)?.trim().parse().ok(),
            Some("slip") => slip = Some(field.bytes().await.map_err(invalid)?),
            _ => {}
        }
    }
    let amount = amount
        .filter(|a| a.is_finite() && *a > 0.0)
        .ok_or_else(|| AppError::BadRequest("amount must be more than 0".to_string()))?;
    let slip = slip
        .filter(|b| !b.is_empty())
        .ok_or_else(|| AppError::BadRequest("Please attach the payment slip".to_string()))?;
    let slip = slip_data_url(slip.to_vec()).await?;
    let booking = bookings::send_slip(&state.pool, &hotel, user.id, id, amount, &slip).await?;
    Ok(Json(ApiResponse::new(booking)))
}

#[utoipa::path(
    get,
    path = "/api/v1/hotel-bookings/{id}/cancellation-quote",
    tag = "Hotels",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Hotel booking UUID")),
    responses((status = 200, description = "The fee and the refund if the booking is cancelled now", body = ApiResponse<HotelCancellationQuote>))
)]
pub async fn cancellation_quote(
    State(state): State<AppState>,
    Extension(hotel): Extension<HotelClient>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<HotelCancellationQuote>>> {
    let quote = bookings::cancellation_quote(&state.pool, &hotel, user.id, id).await?;
    Ok(Json(ApiResponse::new(quote)))
}

#[utoipa::path(
    post,
    path = "/api/v1/hotel-bookings/{id}/cancel",
    tag = "Hotels",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Hotel booking UUID")),
    request_body = CancelHotelBookingRequest,
    responses(
        (status = 200, description = "Cancelled", body = ApiResponse<HotelBooking>),
        (status = 409, description = "It can no longer be cancelled here, or the refund changed")
    )
)]
pub async fn cancel_booking(
    State(state): State<AppState>,
    Extension(hotel): Extension<HotelClient>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CancelHotelBookingRequest>,
) -> AppResult<Json<ApiResponse<HotelBooking>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let booking = bookings::cancel(&state.pool, &hotel, user.id, id, req).await?;
    Ok(Json(ApiResponse::new(booking)))
}
