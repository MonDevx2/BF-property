use crate::dto::common::ApiResponse;
use crate::dto::rental::{
    AnswerRepairRequest, BillPaidRequest, DecideBillRequest, EndRentalRequest, InviteCodeRequest, InvitePreview, Rental,
    RentalBill, RentalBillDetail, RentalDetail, RentalFile, RentalFileForm, RentalInvite, RentalList, RentalRepair,
    RentalRepairForm, SaveBillRequest, SaveRentalRequest,
};
use crate::dto::hotel::HotelSlipForm;
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::services::{rental_bill_service as bills, rental_repair_service as repairs, rental_service as rentals};
use crate::utils::upload::private_photo;
use crate::AppState;
use axum::extract::{Multipart, Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use uuid::Uuid;
use validator::Validate;

/// The parts of a form: texts by name, and files with the name they came with
#[derive(Default)]
struct Form {
    texts: Vec<(String, String)>,
    files: Vec<(String, Vec<u8>)>,
}

impl Form {
    async fn read(mut multipart: Multipart, max_files: usize) -> AppResult<Self> {
        let invalid = |e| AppError::BadRequest(format!("Invalid multipart payload: {e}"));
        let mut form = Self::default();
        while let Some(field) = multipart.next_field().await.map_err(invalid)? {
            let name = field.name().unwrap_or_default().to_string();
            if let Some(file) = field.file_name().map(str::to_string) {
                let bytes = field.bytes().await.map_err(invalid)?;
                if bytes.is_empty() {
                    continue;
                }
                if form.files.len() == max_files {
                    return Err(AppError::BadRequest(format!("At most {max_files} file(s) at a time")));
                }
                form.files.push((file, bytes.to_vec()));
            } else if form.texts.len() < 10 {
                form.texts.push((name, field.text().await.map_err(invalid)?));
            }
        }
        Ok(form)
    }

    fn text(&self, name: &str) -> &str {
        self.texts.iter().find(|(n, _)| n == name).map_or("", |(_, text)| text)
    }

    fn one_file(self) -> AppResult<(String, Vec<u8>)> {
        self.files
            .into_iter()
            .next()
            .ok_or_else(|| AppError::BadRequest("Please attach a file".to_string()))
    }
}

/// For the two people of the rental only, so no shared cache may keep it
fn private_file(name: &str, mime: &str, bytes: Vec<u8>) -> Response {
    let encoded: String = name
        .bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") })
        .collect();
    let how = if mime == "image/jpeg" { "inline" } else { "attachment" };
    (
        [
            (header::CONTENT_TYPE, mime.to_string()),
            (header::CONTENT_DISPOSITION, format!("{how}; filename*=UTF-8''{encoded}")),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
            (header::CONTENT_SECURITY_POLICY, "default-src 'none'; sandbox".to_string()),
        ],
        bytes,
    )
        .into_response()
}

#[utoipa::path(
    get,
    path = "/api/v1/rentals",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Rooms the reader lets or rents, with what each one waits for", body = ApiResponse<RentalList>))
)]
pub async fn list(State(state): State<AppState>, user: AuthUser) -> AppResult<Json<ApiResponse<RentalList>>> {
    Ok(Json(ApiResponse::new(rentals::list(&state.pool, user.id).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    request_body = SaveRentalRequest,
    responses((status = 201, description = "The contract is kept. Its first bill comes on the next bill day", body = ApiResponse<Rental>))
)]
pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<SaveRentalRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<Rental>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let rental = rentals::create(&state.pool, user.id, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(rental))))
}

#[utoipa::path(
    get,
    path = "/api/v1/rentals/{id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    responses((status = 200, description = "Contract, bills, repairs and files", body = ApiResponse<RentalDetail>))
)]
pub async fn get(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<RentalDetail>>> {
    Ok(Json(ApiResponse::new(rentals::detail(&state.pool, user.id, id).await?)))
}

#[utoipa::path(
    put,
    path = "/api/v1/rentals/{id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    request_body = SaveRentalRequest,
    responses((status = 200, description = "The new terms count from the next bill", body = ApiResponse<Rental>))
)]
pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SaveRentalRequest>,
) -> AppResult<Json<ApiResponse<Rental>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(rentals::update(&state.pool, user.id, id, req).await?)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/rentals/{id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    responses(
        (status = 204, description = "Entered by mistake and gone"),
        (status = 409, description = "It has a tenant or a payment, so it can only end")
    )
)]
pub async fn remove(State(state): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    rentals::remove(&state.pool, user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals/{id}/end",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    request_body = EndRentalRequest,
    responses((status = 200, description = "No more bills are written by themselves", body = ApiResponse<Rental>))
)]
pub async fn end(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<EndRentalRequest>,
) -> AppResult<Json<ApiResponse<Rental>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(rentals::end(&state.pool, &state.mailer, user.id, id, req).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals/{id}/invite",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    responses((status = 200, description = "A link for the tenant. The one before it stops working", body = ApiResponse<RentalInvite>))
)]
pub async fn invite(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<RentalInvite>>> {
    Ok(Json(ApiResponse::new(rentals::invite(&state.pool, user.id, id).await?)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/rentals/{id}/tenant",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    responses((status = 204, description = "That account no longer sees the rental"))
)]
pub async fn unlink_tenant(State(state): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    rentals::unlink_tenant(&state.pool, user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals/invitations/look",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    request_body = InviteCodeRequest,
    responses((status = 200, description = "What the invitation is for", body = ApiResponse<InvitePreview>))
)]
pub async fn look_at_invite(
    State(state): State<AppState>,
    _user: AuthUser,
    Json(req): Json<InviteCodeRequest>,
) -> AppResult<Json<ApiResponse<InvitePreview>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(rentals::preview(&state.pool, &req.code).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals/invitations/accept",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    request_body = InviteCodeRequest,
    responses((status = 200, description = "The reader is the tenant now", body = ApiResponse<Rental>))
)]
pub async fn join(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<InviteCodeRequest>,
) -> AppResult<Json<ApiResponse<Rental>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(rentals::join(&state.pool, &state.mailer, user.id, &req.code).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals/{id}/files",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    request_body(content = RentalFileForm, content_type = "multipart/form-data"),
    responses((status = 201, description = "Kept for the owner and the tenant only", body = ApiResponse<RentalFile>))
)]
pub async fn add_file(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> AppResult<(StatusCode, Json<ApiResponse<RentalFile>>)> {
    let (name, bytes) = Form::read(multipart, 1).await?.one_file()?;
    let file = rentals::add_file(&state.pool, user.id, id, &name, bytes).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(file))))
}

#[utoipa::path(
    get,
    path = "/api/v1/rentals/{id}/files/{file_id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID"), ("file_id" = Uuid, Path, description = "File UUID")),
    responses((status = 200, description = "The picture or the PDF"))
)]
pub async fn get_file(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, file_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Response> {
    let (name, mime, bytes) = rentals::file(&state.pool, user.id, id, file_id).await?;
    Ok(private_file(&name, &mime, bytes))
}

#[utoipa::path(
    delete,
    path = "/api/v1/rentals/{id}/files/{file_id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID"), ("file_id" = Uuid, Path, description = "File UUID")),
    responses((status = 204, description = "Gone"))
)]
pub async fn remove_file(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, file_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    rentals::remove_file(&state.pool, user.id, id, file_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals/{id}/bills",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    request_body = SaveBillRequest,
    responses(
        (status = 201, description = "A bill by hand", body = ApiResponse<RentalBill>),
        (status = 409, description = "This month already has a bill")
    )
)]
pub async fn create_bill(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SaveBillRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<RentalBill>>)> {
    req.validate().map_err(AppError::from_validation_errors)?;
    let bill = bills::create(&state.pool, &state.mailer, user.id, id, req).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(bill))))
}

#[utoipa::path(
    get,
    path = "/api/v1/rental-bills/{id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bill UUID")),
    responses((status = 200, description = "The bill, with its PromptPay QR while it can be paid", body = ApiResponse<RentalBillDetail>))
)]
pub async fn get_bill(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<RentalBillDetail>>> {
    Ok(Json(ApiResponse::new(bills::detail(&state.pool, user.id, id).await?)))
}

#[utoipa::path(
    put,
    path = "/api/v1/rental-bills/{id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bill UUID")),
    request_body = SaveBillRequest,
    responses(
        (status = 200, description = "Saved, and sent when issue is true", body = ApiResponse<RentalBill>),
        (status = 409, description = "It was already paid or cancelled")
    )
)]
pub async fn update_bill(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SaveBillRequest>,
) -> AppResult<Json<ApiResponse<RentalBill>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(bills::update(&state.pool, &state.mailer, user.id, id, req).await?)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/rental-bills/{id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bill UUID")),
    responses((status = 200, description = "Cancelled before it was paid", body = ApiResponse<RentalBill>))
)]
pub async fn cancel_bill(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<RentalBill>>> {
    Ok(Json(ApiResponse::new(bills::cancel(&state.pool, user.id, id).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/rental-bills/{id}/slip",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bill UUID")),
    request_body(content = HotelSlipForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, description = "The slip waits for the owner", body = ApiResponse<RentalBill>),
        (status = 409, description = "The slip was already used")
    )
)]
pub async fn send_slip(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> AppResult<Json<ApiResponse<RentalBill>>> {
    let (_, bytes) = Form::read(multipart, 1).await?.one_file()?;
    let slip = private_photo(bytes).await?;
    Ok(Json(ApiResponse::new(bills::send_slip(&state.pool, &state.mailer, user.id, id, slip).await?)))
}

#[utoipa::path(
    get,
    path = "/api/v1/rental-bills/{id}/slip",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bill UUID")),
    responses((status = 200, description = "The slip as a JPEG"))
)]
pub async fn get_slip(State(state): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> AppResult<Response> {
    Ok(private_file("slip.jpg", "image/jpeg", bills::slip(&state.pool, user.id, id).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/rental-bills/{id}/decide",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bill UUID")),
    request_body = DecideBillRequest,
    responses((status = 200, description = "The owner confirmed the money or turned the slip down", body = ApiResponse<RentalBill>))
)]
pub async fn decide_bill(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<DecideBillRequest>,
) -> AppResult<Json<ApiResponse<RentalBill>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(bills::decide(&state.pool, &state.mailer, user.id, id, req).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/rental-bills/{id}/paid",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Bill UUID")),
    request_body = BillPaidRequest,
    responses((status = 200, description = "Paid without a slip", body = ApiResponse<RentalBill>))
)]
pub async fn mark_paid(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<BillPaidRequest>,
) -> AppResult<Json<ApiResponse<RentalBill>>> {
    Ok(Json(ApiResponse::new(bills::mark_paid(&state.pool, &state.mailer, user.id, id, &req.how).await?)))
}

#[utoipa::path(
    post,
    path = "/api/v1/rentals/{id}/repairs",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Rental UUID")),
    request_body(content = RentalRepairForm, content_type = "multipart/form-data"),
    responses((status = 201, description = "The other side is told", body = ApiResponse<RentalRepair>))
)]
pub async fn create_repair(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> AppResult<(StatusCode, Json<ApiResponse<RentalRepair>>)> {
    // Before the pictures are worked on: a stranger gets no further than this
    rentals::find(&state.pool, user.id, id).await?;
    let mut form = Form::read(multipart, repairs::MAX_PHOTOS).await?;
    let mut photos = Vec::new();
    for (_, bytes) in std::mem::take(&mut form.files) {
        photos.push(private_photo(bytes).await?);
    }
    let (title, detail) = (form.text("title"), form.text("detail"));
    let repair = repairs::create(&state.pool, &state.mailer, user.id, id, title, detail, photos).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(repair))))
}

#[utoipa::path(
    patch,
    path = "/api/v1/rental-repairs/{id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Repair UUID")),
    request_body = AnswerRepairRequest,
    responses((status = 200, description = "Planned, done or cancelled. A tenant can only cancel", body = ApiResponse<RentalRepair>))
)]
pub async fn answer_repair(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AnswerRepairRequest>,
) -> AppResult<Json<ApiResponse<RentalRepair>>> {
    req.validate().map_err(AppError::from_validation_errors)?;
    Ok(Json(ApiResponse::new(repairs::answer(&state.pool, &state.mailer, user.id, id, req).await?)))
}

#[utoipa::path(
    get,
    path = "/api/v1/rental-repairs/{id}/photos/{photo_id}",
    tag = "Rentals",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Repair UUID"), ("photo_id" = Uuid, Path, description = "Photo UUID")),
    responses((status = 200, description = "The photo as a JPEG"))
)]
pub async fn repair_photo(
    State(state): State<AppState>,
    user: AuthUser,
    Path((id, photo_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Response> {
    Ok(private_file("repair.jpg", "image/jpeg", repairs::photo(&state.pool, user.id, id, photo_id).await?))
}
