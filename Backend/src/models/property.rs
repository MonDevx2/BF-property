use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct ImageItem {
    pub original: String,
    pub thumbnail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct NearbyPlace {
    pub name: String,
    pub distance_meters: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct PropertyRow {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub slug: String,
    pub name: String,
    pub project_name: Option<String>,
    pub building: Option<String>,
    pub property_type: i16,
    pub listing_intent: String,
    pub status: i16,
    pub price: i64,
    pub rent_deposit: Option<i64>,
    pub min_lease_months: Option<i32>,
    pub is_verified: bool,
    pub is_featured: bool,
    pub featured_until: Option<DateTime<Utc>>,
    pub virtual_tour_url: Option<String>,
    pub video_tour_url: Option<String>,
    pub last_price: Option<i64>,
    pub property_size: f64,
    pub family_size: i16,
    pub bedrooms: i32,
    pub bathrooms: i32,
    pub floors: i32,
    pub parking_spaces: i32,
    pub year_built: Option<i32>,
    pub detail: String,
    pub latitude: f64,
    pub longitude: f64,
    pub address: String,
    pub landmark: String,
    pub sub_district: String,
    pub district: String,
    pub province: String,
    pub zip_code: String,
    pub furniture: Value,
    pub central_services: Value,
    pub nearby_places: Value,
    pub first_image: Option<String>,
    pub outside_images: Value,
    pub inside_images: Value,
    pub contact_email: String,
    pub owner_name: String,
    pub view_count: i64,
    pub share_count: i64,
    pub review_status: String,
    pub review_note: Option<String>,
    #[sqlx(default)]
    pub asked_at: Option<DateTime<Utc>>,
    pub is_favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PropertyDto {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub slug: String,
    pub name: String,
    pub project_name: Option<String>,
    pub building: Option<String>,
    pub property_type: i16,
    pub listing_intent: String,
    pub status: i16,
    pub price: i64,
    pub rent_deposit: Option<i64>,
    pub min_lease_months: Option<i32>,
    pub is_verified: bool,
    pub is_featured: bool,
    pub featured_until: Option<DateTime<Utc>>,
    pub virtual_tour_url: Option<String>,
    pub video_tour_url: Option<String>,
    pub last_price: Option<i64>,
    pub property_size: f64,
    pub price_per_unit: f64,
    pub family_size: i16,
    pub bedrooms: i32,
    pub bathrooms: i32,
    pub floors: i32,
    pub parking_spaces: i32,
    pub year_built: Option<i32>,
    pub detail: String,
    pub latitude: f64,
    pub longitude: f64,
    pub address: String,
    pub landmark: String,
    pub sub_district: String,
    pub district: String,
    pub province: String,
    pub zip_code: String,
    pub furniture: Vec<String>,
    pub central_services: Vec<String>,
    pub nearby_places: Vec<NearbyPlace>,
    pub first_image: Option<String>,
    pub outside_images: Vec<ImageItem>,
    pub inside_images: Vec<ImageItem>,
    pub contact_email: String,
    pub owner_name: String,
    pub view_count: i64,
    pub share_count: i64,
    /// pending, approved or rejected. Visitors only ever receive approved listings.
    pub review_status: String,
    /// What the reviewer asked the owner to fix
    pub review_note: Option<String>,
    /// Since when the owner is asked whether this is still available. With status 4, no answer came in time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_at: Option<DateTime<Utc>>,
    pub is_favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PropertyDto {
    pub fn is_public(&self) -> bool {
        self.status != 4 && self.review_status == "approved"
    }
}

impl From<PropertyRow> for PropertyDto {
    fn from(r: PropertyRow) -> Self {
        let price_per_unit = if r.property_size > 0.0 {
            ((r.price as f64) / r.property_size * 100.0).round() / 100.0
        } else {
            0.0
        };
        let furniture: Vec<String> = serde_json::from_value(r.furniture).unwrap_or_default();
        let central_services: Vec<String> =
            serde_json::from_value(r.central_services).unwrap_or_default();
        let nearby_places: Vec<NearbyPlace> =
            serde_json::from_value(r.nearby_places).unwrap_or_default();
        let outside_images: Vec<ImageItem> =
            serde_json::from_value(r.outside_images).unwrap_or_default();
        let inside_images: Vec<ImageItem> =
            serde_json::from_value(r.inside_images).unwrap_or_default();
        let active_featured =
            r.is_featured && r.featured_until.map(|t| t > Utc::now()).unwrap_or(true);

        Self {
            id: r.id,
            owner_id: r.owner_id,
            slug: r.slug,
            name: r.name,
            project_name: r.project_name,
            building: r.building,
            property_type: r.property_type,
            listing_intent: r.listing_intent,
            status: r.status,
            price: r.price,
            rent_deposit: r.rent_deposit,
            min_lease_months: r.min_lease_months,
            is_verified: r.is_verified,
            is_featured: active_featured,
            featured_until: r.featured_until,
            virtual_tour_url: r.virtual_tour_url,
            video_tour_url: r.video_tour_url,
            last_price: r.last_price,
            property_size: r.property_size,
            price_per_unit,
            family_size: r.family_size,
            bedrooms: r.bedrooms,
            bathrooms: r.bathrooms,
            floors: r.floors,
            parking_spaces: r.parking_spaces,
            year_built: r.year_built,
            detail: r.detail,
            latitude: r.latitude,
            longitude: r.longitude,
            address: r.address,
            landmark: r.landmark,
            sub_district: r.sub_district,
            district: r.district,
            province: r.province,
            zip_code: r.zip_code,
            furniture,
            central_services,
            nearby_places,
            first_image: r.first_image,
            outside_images,
            inside_images,
            contact_email: r.contact_email,
            owner_name: r.owner_name,
            view_count: r.view_count,
            share_count: r.share_count,
            review_status: r.review_status,
            review_note: r.review_note,
            asked_at: r.asked_at,
            is_favorite: r.is_favorite,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
