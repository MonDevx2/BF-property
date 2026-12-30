use crate::dto::admin::{
    AdminOverviewResponse, AdminPropertyItem, AdminUserItem, FeaturePropertyRequest,
    UpdateChatReportRequest, UpdateSystemSettingsRequest, UpdateUserRoleRequest,
    VerifyAgentRequest, VerifyPropertyRequest,
};
use crate::dto::alert::CreateSavedSearchRequest;
use crate::dto::auth::{
    AuthResponse, ChangePasswordRequest, EmailVerificationResponse, ForgotPasswordRequest,
    LoginRequest, LogoutRequest, RefreshRequest, RegisterRequest, ResetPasswordRequest,
    VerifyEmailRequest,
};
use crate::dto::chat::{
    BlockUserRequest, CreateChatReportRequest, CreateChatRoomRequest, RegisterPushDeviceRequest,
    SendChatMessageRequest, UpdateViewingCardRequest, WsTicketResponse,
};
use crate::dto::common::{
    AnnouncementDto, ApiResponse, HealthResponse, MessageResponse, PaginatedResponse,
    PaginationMeta, SystemStatusResponse,
};
use crate::dto::inquiry::{
    CreateInquiryReplyRequest, CreateInquiryRequest, SubscribeRequest,
    UpdateAppointmentStatusRequest,
};
use crate::dto::property::{
    BoostPropertyRequest, CreatePropertyRequest, FavoriteToggleResponse, OwnerAnalyticsResponse,
    PropertyAnalyticsItem, UpdatePropertyStatusRequest, UploadImagesResponse,
};
use crate::dto::report::{CreatePropertyReportRequest, UpdateReportStatusRequest};
use crate::dto::user::UpdateProfileRequest;
use crate::error::{ErrorBody, ErrorResponse};
use crate::handlers;
use crate::models::alert::{NotificationItem, NotificationsResponse, SavedSearch};
use crate::models::chat::{
    BlockedUserItem, ChatMessageDto, ChatReportItem, ChatRoomSummary, ChatRoomsListResponse,
    PushSubscriptionItem,
};
use crate::models::inquiry::{
    ContactInquiry, InquiryReply, InquiryThreadSummary, MyInquiriesResponse, Subscription,
};
use crate::models::market::{
    AgentProfileResponse, AgentProfileStats, AgentSummary, MarketStatsResponse,
    PriceEstimateResponse,
};
use crate::models::property::{ImageItem, NearbyPlace, PropertyDto};
use crate::models::reference::{LabeledOption, ReferenceOptions};
use crate::models::report::{AdminReportItem, PropertyReport};
use crate::models::user::UserProfile;
use crate::services::audit_service::SecurityAuditLog;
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
        version = "2.3.0",
        description = "Standardized Rust (Axum + SQLx + PostgreSQL + WebSocket) REST API for BF-property Web & Mobile"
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
        handlers::auth::request_email_verification,
        handlers::auth::verify_email,
        handlers::users::get_me,
        handlers::users::update_me,
        handlers::users::upload_avatar,
        handlers::agents::list_agents,
        handlers::agents::get_agent,
        handlers::agents::market_stats,
        handlers::agents::price_estimate,
        handlers::agents::boost_property,
        handlers::properties::list_properties,
        handlers::properties::recommended_properties,
        handlers::properties::my_properties,
        handlers::properties::owner_analytics,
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
        handlers::inquiries::my_inquiries,
        handlers::inquiries::list_replies,
        handlers::inquiries::create_reply,
        handlers::inquiries::update_appointment,
        handlers::chat::create_room,
        handlers::chat::list_rooms,
        handlers::chat::list_messages,
        handlers::chat::send_message,
        handlers::chat::update_viewing_card,
        handlers::chat::mark_read,
        handlers::chat::list_blocks,
        handlers::chat::block_user,
        handlers::chat::unblock_user,
        handlers::chat::report_room,
        handlers::chat::issue_ws_ticket,
        handlers::alerts::list_saved_searches,
        handlers::alerts::create_saved_search,
        handlers::alerts::delete_saved_search,
        handlers::alerts::list_notifications,
        handlers::alerts::mark_notification_read,
        handlers::alerts::mark_all_notifications_read,
        handlers::alerts::list_push_devices,
        handlers::alerts::register_push_device,
        handlers::alerts::delete_push_device,
        handlers::reports::report_property,
        handlers::admin::overview,
        handlers::admin::list_users,
        handlers::admin::update_user_role,
        handlers::admin::verify_agent,
        handlers::admin::list_properties,
        handlers::admin::verify_property,
        handlers::admin::feature_property,
        handlers::admin::delete_property,
        handlers::admin::list_reports,
        handlers::admin::update_report,
        handlers::admin::list_chat_reports,
        handlers::admin::update_chat_report,
        handlers::admin::list_audit_logs,
        handlers::admin::update_system_settings,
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
        VerifyEmailRequest,
        EmailVerificationResponse,
        AuthResponse,
        UpdateProfileRequest,
        ImageItem,
        NearbyPlace,
        PropertyDto,
        CreatePropertyRequest,
        UpdatePropertyStatusRequest,
        BoostPropertyRequest,
        FavoriteToggleResponse,
        UploadImagesResponse,
        PropertyAnalyticsItem,
        OwnerAnalyticsResponse,
        AgentSummary,
        AgentProfileStats,
        AgentProfileResponse,
        MarketStatsResponse,
        PriceEstimateResponse,
        ContactInquiry,
        InquiryThreadSummary,
        InquiryReply,
        MyInquiriesResponse,
        CreateInquiryRequest,
        CreateInquiryReplyRequest,
        UpdateAppointmentStatusRequest,
        ChatRoomSummary,
        ChatMessageDto,
        ChatRoomsListResponse,
        BlockedUserItem,
        ChatReportItem,
        PushSubscriptionItem,
        CreateChatRoomRequest,
        SendChatMessageRequest,
        UpdateViewingCardRequest,
        BlockUserRequest,
        CreateChatReportRequest,
        RegisterPushDeviceRequest,
        WsTicketResponse,
        SavedSearch,
        CreateSavedSearchRequest,
        NotificationItem,
        NotificationsResponse,
        PropertyReport,
        AdminReportItem,
        CreatePropertyReportRequest,
        UpdateReportStatusRequest,
        AdminOverviewResponse,
        AdminUserItem,
        AdminPropertyItem,
        SecurityAuditLog,
        UpdateUserRoleRequest,
        VerifyPropertyRequest,
        FeaturePropertyRequest,
        VerifyAgentRequest,
        UpdateChatReportRequest,
        UpdateSystemSettingsRequest,
        Subscription,
        SubscribeRequest,
        LabeledOption,
        ReferenceOptions,
        ExchangeRatesDto,
        ApiResponse<HealthResponse>,
        ApiResponse<MessageResponse>,
        ApiResponse<SystemStatusResponse>,
        ApiResponse<AuthResponse>,
        ApiResponse<EmailVerificationResponse>,
        ApiResponse<UserProfile>,
        ApiResponse<PropertyDto>,
        ApiResponse<Vec<PropertyDto>>,
        ApiResponse<FavoriteToggleResponse>,
        ApiResponse<UploadImagesResponse>,
        ApiResponse<OwnerAnalyticsResponse>,
        ApiResponse<Vec<AgentSummary>>,
        ApiResponse<AgentProfileResponse>,
        ApiResponse<MarketStatsResponse>,
        ApiResponse<PriceEstimateResponse>,
        ApiResponse<ContactInquiry>,
        ApiResponse<Vec<ContactInquiry>>,
        ApiResponse<MyInquiriesResponse>,
        ApiResponse<InquiryReply>,
        ApiResponse<Vec<InquiryReply>>,
        ApiResponse<ChatRoomSummary>,
        ApiResponse<ChatMessageDto>,
        ApiResponse<Vec<ChatMessageDto>>,
        ApiResponse<ChatRoomsListResponse>,
        ApiResponse<Vec<BlockedUserItem>>,
        ApiResponse<ChatReportItem>,
        ApiResponse<Vec<ChatReportItem>>,
        ApiResponse<PushSubscriptionItem>,
        ApiResponse<Vec<PushSubscriptionItem>>,
        ApiResponse<WsTicketResponse>,
        ApiResponse<SavedSearch>,
        ApiResponse<Vec<SavedSearch>>,
        ApiResponse<NotificationItem>,
        ApiResponse<NotificationsResponse>,
        ApiResponse<PropertyReport>,
        ApiResponse<Vec<AdminReportItem>>,
        ApiResponse<Vec<SecurityAuditLog>>,
        ApiResponse<AdminOverviewResponse>,
        ApiResponse<AdminUserItem>,
        ApiResponse<AdminPropertyItem>,
        ApiResponse<Subscription>,
        ApiResponse<Vec<String>>,
        ApiResponse<ReferenceOptions>,
        ApiResponse<ExchangeRatesDto>,
        PaginatedResponse<PropertyDto>,
        PaginatedResponse<AdminUserItem>,
        PaginatedResponse<AdminPropertyItem>,
    ))
)
]
pub struct ApiDoc;
