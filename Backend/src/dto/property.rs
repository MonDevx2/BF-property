use crate::models::property::{ImageItem, NearbyPlace};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct CreatePropertyRequest {
    #[validate(length(min = 3, max = 150, message = "Name must be 3-150 characters"))]
    pub name: String,
    #[validate(length(max = 120))]
    pub project_name: Option<String>,
    #[validate(length(max = 120))]
    pub building: Option<String>,
    #[validate(range(
        min = 1,
        max = 3,
        message = "property_type must be 1 (House), 2 (Townhouse), or 3 (Condo)"
    ))]
    pub property_type: i16,
    #[validate(length(max = 10))]
    pub listing_intent: Option<String>,
    #[validate(range(min = 1, max = 4, message = "status must be 1..4"))]
    pub status: Option<i16>,
    #[validate(range(
        min = 0,
        max = 100_000_000_000i64,
        message = "price must be non-negative"
    ))]
    pub price: i64,
    #[validate(range(min = 0, max = 100_000_000_000i64))]
    pub rent_deposit: Option<i64>,
    #[validate(range(min = 1, max = 120))]
    pub min_lease_months: Option<i32>,
    #[validate(range(
        min = 1.0,
        max = 1_000_000.0,
        message = "property_size must be positive"
    ))]
    pub property_size: f64,
    #[validate(range(min = 1, max = 3, message = "family_size must be 1..3"))]
    pub family_size: Option<i16>,
    #[validate(range(min = 0, max = 50))]
    pub bedrooms: i32,
    #[validate(range(min = 0, max = 50))]
    pub bathrooms: i32,
    #[validate(range(min = 0, max = 200))]
    pub floors: Option<i32>,
    #[validate(range(min = 0, max = 50))]
    pub parking_spaces: Option<i32>,
    #[validate(range(min = 1900, max = 2100))]
    pub year_built: Option<i32>,
    #[validate(length(max = 5000))]
    pub detail: Option<String>,
    #[validate(range(min = -90.0, max = 90.0))]
    pub latitude: Option<f64>,
    #[validate(range(min = -180.0, max = 180.0))]
    pub longitude: Option<f64>,
    #[validate(length(max = 250))]
    pub address: Option<String>,
    #[validate(length(max = 200))]
    pub landmark: Option<String>,
    #[validate(length(max = 120))]
    pub sub_district: Option<String>,
    #[validate(length(max = 120))]
    pub district: Option<String>,
    #[validate(length(min = 1, max = 100, message = "Province is required"))]
    pub province: String,
    #[validate(length(max = 10))]
    pub zip_code: Option<String>,
    pub furniture: Option<Vec<String>>,
    pub central_services: Option<Vec<String>>,
    pub nearby_places: Option<Vec<NearbyPlace>>,
    pub first_image: Option<String>,
    pub outside_images: Option<Vec<ImageItem>>,
    pub inside_images: Option<Vec<ImageItem>>,
    #[validate(length(max = 500))]
    pub virtual_tour_url: Option<String>,
    #[validate(length(max = 500))]
    pub video_tour_url: Option<String>,
    #[validate(email(message = "Invalid contact email"))]
    pub contact_email: Option<String>,
}

pub fn normalize_listing_intent(raw: Option<&str>) -> &'static str {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("rent") => "rent",
        _ => "sale",
    }
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdatePropertyStatusRequest {
    #[validate(range(min = 1, max = 4, message = "status must be 1..4"))]
    pub status: i16,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct BoostPropertyRequest {
    pub is_featured: bool,
    pub days: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct PropertyListQuery {
    pub q: Option<String>,
    pub property_type: Option<i16>,
    pub listing_intent: Option<String>,
    pub verified_only: Option<bool>,
    pub featured_only: Option<bool>,
    pub province: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub min_size: Option<f64>,
    pub max_size: Option<f64>,
    pub family_size: Option<i16>,
    pub bedrooms: Option<i32>,
    pub bathrooms: Option<i32>,
    pub parking_spaces: Option<i32>,
    pub has_furniture: Option<bool>,
    pub min_lat: Option<f64>,
    pub max_lat: Option<f64>,
    pub min_lng: Option<f64>,
    pub max_lng: Option<f64>,
    pub transit_station: Option<String>,
    pub center_lat: Option<f64>,
    pub center_lng: Option<f64>,
    pub radius_km: Option<f64>,
    pub sort: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct MyPropertiesQuery {
    pub q: Option<String>,
    pub status: Option<i16>,
    pub sort: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct RecommendedQuery {
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct SimilarPropertiesQuery {
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct FavoritesQuery {
    pub sort: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FavoriteToggleResponse {
    pub property_id: Uuid,
    pub is_favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UploadImagesResponse {
    pub urls: Vec<ImageItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PropertyAnalyticsItem {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub listing_intent: String,
    pub status: i16,
    pub is_verified: bool,
    pub price: i64,
    pub view_count: i64,
    pub share_count: i64,
    pub favorite_count: i64,
    pub inquiry_count: i64,
    pub pending_appointments: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct OwnerAnalyticsResponse {
    pub total_listings: i64,
    pub verified_listings: i64,
    pub total_views: i64,
    pub total_shares: i64,
    pub total_favorites: i64,
    pub total_inquiries: i64,
    pub pending_appointments: i64,
    pub properties: Vec<PropertyAnalyticsItem>,
}

#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct RecordShareRequest {
    #[validate(length(min = 1, max = 32))]
    pub channel: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecordShareResponse {
    pub property_id: Uuid,
    pub share_count: i64,
    pub channel: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct SitemapItem {
    pub slug: String,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_create_property_bounds() {
        let bad = CreatePropertyRequest {
            name: "Hi".into(),
            project_name: None,
            building: None,
            property_type: 9,
            listing_intent: Some("sale".into()),
            status: Some(5),
            price: -10,
            rent_deposit: None,
            min_lease_months: None,
            property_size: 0.0,
            family_size: Some(4),
            bedrooms: 2,
            bathrooms: 1,
            floors: Some(1),
            parking_spaces: Some(1),
            year_built: Some(1800),
            detail: None,
            latitude: Some(95.0),
            longitude: Some(100.0),
            address: None,
            landmark: None,
            sub_district: None,
            district: None,
            province: "".into(),
            zip_code: None,
            furniture: None,
            central_services: None,
            nearby_places: None,
            first_image: None,
            outside_images: None,
            inside_images: None,
            virtual_tour_url: None,
            video_tour_url: None,
            contact_email: Some("invalid".into()),
        };
        let errs = bad.validate().unwrap_err();
        let fields = errs.field_errors();
        assert!(fields.contains_key("name"));
        assert!(fields.contains_key("property_type"));
        assert!(fields.contains_key("status"));
        assert!(fields.contains_key("price"));
        assert!(fields.contains_key("property_size"));
        assert!(fields.contains_key("family_size"));
        assert!(fields.contains_key("year_built"));
        assert!(fields.contains_key("latitude"));
        assert!(fields.contains_key("province"));
        assert!(fields.contains_key("contact_email"));
    }

    #[test]
    fn normalizes_listing_intent() {
        assert_eq!(normalize_listing_intent(Some("rent")), "rent");
        assert_eq!(normalize_listing_intent(Some("RENT")), "rent");
        assert_eq!(normalize_listing_intent(Some("sale")), "sale");
        assert_eq!(normalize_listing_intent(None), "sale");
    }
}
