use crate::error::{AppError, AppResult};

pub const MEMBER: &str = "user";
pub const AGENT: &str = "agent";
pub const AGENCY_OWNER: &str = "agency_owner";
pub const MODERATOR: &str = "moderator";
pub const ADMIN: &str = "admin";

pub const ALL: [&str; 5] = [MEMBER, AGENT, AGENCY_OWNER, MODERATOR, ADMIN];

/// Listings that are not sold count against these limits.
const MEMBER_LISTING_LIMIT: i64 = 5;
const AGENT_LISTING_LIMIT: i64 = 100;

/// Agents and agency owners, whose documents an admin has checked, and admins.
pub fn is_professional(role: &str) -> bool {
    matches!(role, AGENT | AGENCY_OWNER | ADMIN)
}

/// Staff who review listings and reports.
pub fn is_staff(role: &str) -> bool {
    matches!(role, MODERATOR | ADMIN)
}

/// `None` means no limit.
pub fn listing_limit(role: &str) -> Option<i64> {
    match role {
        ADMIN => None,
        AGENT | AGENCY_OWNER => Some(AGENT_LISTING_LIMIT),
        _ => Some(MEMBER_LISTING_LIMIT),
    }
}

pub fn require_professional(role: &str) -> AppResult<()> {
    if is_professional(role) {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "This feature is for verified agents. Apply from your profile page.".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_members_and_moderators_have_the_small_limit() {
        assert_eq!(listing_limit(MEMBER), Some(5));
        assert_eq!(listing_limit(MODERATOR), Some(5));
        assert_eq!(listing_limit(AGENT), Some(100));
        assert_eq!(listing_limit(AGENCY_OWNER), Some(100));
        assert_eq!(listing_limit(ADMIN), None);
    }

    #[test]
    fn moderators_are_staff_but_not_agents() {
        assert!(is_staff(MODERATOR) && !is_professional(MODERATOR));
        assert!(is_professional(AGENCY_OWNER) && !is_staff(AGENCY_OWNER));
        assert!(require_professional(MEMBER).is_err());
    }
}
