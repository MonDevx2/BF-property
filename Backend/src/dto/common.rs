use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse<T> {
    pub data: T,
}

impl<T> ApiResponse<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PaginationMeta {
    pub page: u32,
    pub limit: u32,
    pub total: i64,
    pub total_pages: u32,
}

impl PaginationMeta {
    pub fn new(page: u32, limit: u32, total: i64) -> Self {
        let total_pages = if limit == 0 || total <= 0 {
            0
        } else {
            (total as u64).div_ceil(limit as u64) as u32
        };
        Self {
            page,
            limit,
            total,
            total_pages,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub meta: PaginationMeta,
}

impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, page: u32, limit: u32, total: i64) -> Self {
        Self {
            data,
            meta: PaginationMeta::new(page, limit, total),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MessageResponse {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AnnouncementDto {
    pub active: bool,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SystemStatusResponse {
    pub maintenance: bool,
    pub announcement: AnnouncementDto,
    /// Rooms at BFhotel can be searched and booked here.
    pub hotels_enabled: bool,
    /// The price in baht of moving a listing up for 7 days. Absent while boosts are free for agents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boost_price: Option<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_total_pages_properly() {
        assert_eq!(PaginationMeta::new(1, 12, 0).total_pages, 0);
        assert_eq!(PaginationMeta::new(1, 12, 1).total_pages, 1);
        assert_eq!(PaginationMeta::new(1, 12, 12).total_pages, 1);
        assert_eq!(PaginationMeta::new(1, 12, 13).total_pages, 2);
        assert_eq!(PaginationMeta::new(2, 5, 21).total_pages, 5);
    }
}
