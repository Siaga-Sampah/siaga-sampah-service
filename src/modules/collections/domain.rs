use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CollectionStatus {
    InProgress,
    Completed,
}

impl CollectionStatus {
    pub const ALL: [Self; 2] = [Self::InProgress, Self::Completed];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstimatedVolume {
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl EstimatedVolume {
    pub const ALL: [Self; 4] = [Self::Small, Self::Medium, Self::Large, Self::ExtraLarge];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
            Self::ExtraLarge => "extra_large",
        }
    }

    pub const fn default_liters(self) -> i32 {
        match self {
            Self::Small => 120,
            Self::Medium => 320,
            Self::Large => 450,
            Self::ExtraLarge => 800,
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|volume| volume.as_str() == code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WasteCategory {
    Organic,
    Inorganic,
    Mixed,
}

impl WasteCategory {
    pub const ALL: [Self; 3] = [Self::Organic, Self::Inorganic, Self::Mixed];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Organic => "organic",
            Self::Inorganic => "inorganic",
            Self::Mixed => "mixed",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.as_str() == code)
    }
}

#[derive(Debug, Clone)]
pub struct CollectionScan {
    pub id: Uuid,
    pub area_id: Uuid,
    pub user_id: Uuid,
    pub started_at: DateTime<Utc>,
    pub start_photo_key: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub completion_photo_key: Option<String>,
    pub estimated_volume: Option<EstimatedVolume>,
    pub volume_liters: Option<i32>,
    pub dominant_category: Option<WasteCategory>,
    pub status: CollectionStatus,
}

#[cfg(test)]
mod tests {
    use super::EstimatedVolume;

    #[test]
    fn volume_defaults_match_the_contract() {
        assert_eq!(EstimatedVolume::Small.default_liters(), 120);
        assert_eq!(EstimatedVolume::Medium.default_liters(), 320);
        assert_eq!(EstimatedVolume::Large.default_liters(), 450);
        assert_eq!(EstimatedVolume::ExtraLarge.default_liters(), 800);
    }
}
