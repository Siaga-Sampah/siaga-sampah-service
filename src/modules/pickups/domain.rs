use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PickupStatus {
    Submitted,
    Scheduled,
    Completed,
    Rejected,
}

impl PickupStatus {
    pub const ALL: [Self; 4] = [
        Self::Submitted,
        Self::Scheduled,
        Self::Completed,
        Self::Rejected,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Submitted => "submitted",
            Self::Scheduled => "scheduled",
            Self::Completed => "completed",
            Self::Rejected => "rejected",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == code)
    }
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub id: Uuid,
    pub area_id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    pub user_address: String,
    pub event_type: String,
    pub pickup_date: NaiveDate,
    pub status: PickupStatus,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
    pub completed_by: Option<Uuid>,
    pub completed_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}
