use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum HandoverStatus {
    WaitingConfirmation,
    Confirmed,
}

impl HandoverStatus {
    pub const ALL: [Self; 2] = [Self::WaitingConfirmation, Self::Confirmed];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WaitingConfirmation => "waiting_confirmation",
            Self::Confirmed => "confirmed",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == code)
    }
}

#[derive(Debug, Clone)]
pub struct CashHandover {
    pub id: Uuid,
    pub area_id: Uuid,
    pub giver_id: Uuid,
    pub recipient_id: Uuid,
    pub amount: i32,
    pub proof_photo_key: String,
    pub status: HandoverStatus,
    pub submitted_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}
