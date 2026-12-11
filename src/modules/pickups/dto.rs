use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::pickups::domain::{Pickup, PickupStatus};
use crate::shared::clock::to_wib;
use crate::shared::pagination::PaginationQuery;
use crate::shared::response::PageMeta;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ListPickupsQuery {
    pub area_id: Option<Uuid>,
    pub status: Option<PickupStatus>,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

impl ListPickupsQuery {
    pub fn pagination(&self) -> PaginationQuery {
        PaginationQuery {
            page: self.page,
            per_page: self.per_page,
        }
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct MinePickupsQuery {
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

impl MinePickupsQuery {
    pub fn pagination(&self) -> PaginationQuery {
        PaginationQuery {
            page: self.page,
            per_page: self.per_page,
        }
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct TodayPickupsQuery {
    pub area_id: Option<Uuid>,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

impl TodayPickupsQuery {
    pub fn pagination(&self) -> PaginationQuery {
        PaginationQuery {
            page: self.page,
            per_page: self.per_page,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CountPickupsQuery {
    pub area_id: Uuid,
    pub date: NaiveDate,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePickupRequest {
    #[validate(length(min = 1, max = 100, message = "Jenis acara wajib diisi."))]
    pub event_type: String,
    pub pickup_date: NaiveDate,
    #[validate(length(max = 1_000, message = "Catatan maksimal 1000 karakter."))]
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RejectPickupRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PickupResponse {
    pub id: Uuid,
    pub area_id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    pub user_address: String,
    pub event_type: String,
    pub pickup_date: NaiveDate,
    pub status: PickupStatus,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime<FixedOffset>>,
    pub rejection_reason: Option<String>,
    pub completed_by: Option<Uuid>,
    pub completed_at: Option<DateTime<FixedOffset>>,
    pub notes: Option<String>,
    pub created_at: DateTime<FixedOffset>,
}

impl From<&Pickup> for PickupResponse {
    fn from(pickup: &Pickup) -> Self {
        Self {
            id: pickup.id,
            area_id: pickup.area_id,
            user_id: pickup.user_id,
            user_name: pickup.user_name.clone(),
            user_address: pickup.user_address.clone(),
            event_type: pickup.event_type.clone(),
            pickup_date: pickup.pickup_date,
            status: pickup.status,
            reviewed_by: pickup.reviewed_by,
            reviewed_at: pickup.reviewed_at.map(to_wib),
            rejection_reason: pickup.rejection_reason.clone(),
            completed_by: pickup.completed_by,
            completed_at: pickup.completed_at.map(to_wib),
            notes: pickup.notes.clone(),
            created_at: to_wib(pickup.created_at),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PickupEnvelope {
    pub data: PickupResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PickupListResponse {
    pub data: Vec<PickupResponse>,
    pub meta: PageMeta,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PickupCountData {
    pub date: NaiveDate,
    pub count: i64,
    pub limit: i64,
    pub remaining: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PickupCountEnvelope {
    pub data: PickupCountData,
}
