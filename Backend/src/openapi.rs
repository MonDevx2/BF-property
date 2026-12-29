use crate::dto::auth::{
    AuthResponse, ChangePasswordRequest, ForgotPasswordRequest, LoginRequest, LogoutRequest,
    RefreshRequest, RegisterRequest, ResetPasswordRequest,
};
use crate::dto::common::{
    AnnouncementDto, ApiResponse, HealthResponse, MessageResponse, PaginatedResponse,
    PaginationMeta, SystemStatusResponse,
};
use crate::dto::inquiry::{CreateInquiryRequest, SubscribeRequest};
use crate::dto::property::{
    CreatePropertyRequest, FavoriteToggleResponse, UpdatePropertyStatusRequest,
    UploadImagesResponse,
};
use crate::dto::user::UpdateProfileRequest;
use crate::error::{ErrorBody, ErrorResponse};
use crate::handlers;
use crate::models::inquiry::{ContactInquiry, Subscription};
use crate::models::property::{ImageItem, NearbyPlace, PropertyDto};
use crate::models::reference::{LabeledOption, ReferenceOptions};
use crate::models::user::UserProfile;
use crate::services::exchange_rate_service::ExchangeRatesDto;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "BF-property REST API",
        version = "2.0.0",
        description = "Standardized Rust (Axum + SQLx + PostgreSQL) REST API for BF-property Web & Mobile"
    ),
    modifiers(&SecurityAddon),
    paths(
        handlers::health::liveness,
        handlers::health::readiness,
        handlers::health::system_status,
        handlers::auth::register,
        handlers::auth::login,
        handlers::auth::refresh,
        handlers::auth::logout,
        handlers::auth::forgot_password,
        handlers::auth::reset_password,
        handlers::auth::change_password,
        handlers::users::get_me,
        handlers::users::update_me,
        handlers::users::upload_avatar,
        handlers::properties::list_properties,
        handlers::properties::recommended_properties,
        handlers::properties::my_properties,
        handlers::properties::get_property,
        handlers::properties::create_property,
        handlers::properties::update_property,
        handlers::properties::update_status,
        handlers::properties::delete_property,
        handlers::uploads::upload_images,
        handlers::favorites::list_favorites,
        handlers::favorites::add_favorite,
        handlers::favorites::remove_favorite,
        handlers::inquiries::create_inquiry,
        handlers::inquiries::list_inquiries,
        handlers::subscriptions::subscribe,
        handlers::reference::provinces,
        handlers::reference::options,
        handlers::reference::exchange_rates,
    ),
    components(schemas(
        ErrorBody,
        ErrorResponse,
        PaginationMeta,
        HealthResponse,
        MessageResponse,
        AnnouncementDto,
        SystemStatusResponse,
        UserProfile,
        RegisterRequest,
        LoginRequest,
        RefreshRequest,
        LogoutRequest,
        ForgotPasswordRequest,
        ResetPasswordRequest,
        ChangePasswordRequest,
        AuthResponse,
        UpdateProfileRequest,
        ImageItem,
        NearbyPlace,
        PropertyDto,
        CreatePropertyRequest,
        UpdatePropertyStatusRequest,
        FavoriteToggleResponse,
        UploadImagesResponse,
        ContactInquiry,
        CreateInquiryRequest,
        Subscription,
        SubscribeRequest,
        LabeledOption,
        ReferenceOptions,
        ExchangeRatesDto,
        ApiResponse<HealthResponse>,
        ApiResponse<MessageResponse>,
        ApiResponse<SystemStatusResponse>,
        ApiResponse<AuthResponse>,
        ApiResponse<UserProfile>,
        ApiResponse<PropertyDto>,
        ApiResponse<Vec<PropertyDto>>,
        ApiResponse<FavoriteToggleResponse>,
        ApiResponse<UploadImagesResponse>,
        ApiResponse<ContactInquiry>,
        ApiResponse<Vec<ContactInquiry>>,
        ApiResponse<Subscription>,
        ApiResponse<Vec<String>>,
        ApiResponse<ReferenceOptions>,
        ApiResponse<ExchangeRatesDto>,
        PaginatedResponse<PropertyDto>,
    ))
)]
pub struct ApiDoc;
