use crate::models::market::AgentLeadDto;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct RoleApplication {
    pub id: Uuid,
    pub user_id: Uuid,
    pub requested_role: String,
    pub license_no: String,
    pub agency_name: String,
    pub note: String,
    pub status: String,
    pub admin_note: Option<String>,
    pub decided_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AdminRoleApplicationItem {
    pub id: Uuid,
    pub user_id: Uuid,
    pub display_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub current_role: String,
    pub requested_role: String,
    pub license_no: String,
    pub agency_name: String,
    pub note: String,
    pub status: String,
    pub admin_note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub decided_at: Option<DateTime<Utc>>,
}

/// One person in the agency, with numbers over all their listings and customers
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AgencyMember {
    pub user_id: Uuid,
    pub display_name: String,
    pub email: String,
    pub photo_url: Option<String>,
    pub is_owner: bool,
    /// invited or active. An invited agent's numbers stay at zero until they join.
    pub status: String,
    pub live_listings: i64,
    pub total_views: i64,
    pub inquiries: i64,
    pub open_leads: i64,
    pub closed_leads: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgencyResponse {
    pub id: Uuid,
    pub name: String,
    pub owner_name: String,
    /// True when the signed-in user runs this agency
    pub is_owner: bool,
    /// The whole team for the owner; empty for an agent in the team
    pub members: Vec<AgencyMember>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AgencyInvitation {
    pub agency_id: Uuid,
    pub agency_name: String,
    pub owner_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TeamLead {
    pub owner_name: String,
    pub lead: AgentLeadDto,
}
