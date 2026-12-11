use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::collections::domain::{
    CollectionScan, CollectionStatus, EstimatedVolume, WasteCategory,
};
use crate::shared::clock::to_wib;
use crate::shared::media::MediaUrl;
use crate::shared::response::PageMeta;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ListCollectionScansQuery {
    pub area_id: Uuid,
    pub date: Option<NaiveDate>,
    pub status: Option<CollectionStatus>,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

impl ListCollectionScansQuery {
    pub fn pagination(&self) -> crate::shared::pagination::PaginationQuery {
        crate::shared::pagination::PaginationQuery {
            page: self.page,
            per_page: self.per_page,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ActiveCollectionScanQuery {
    pub area_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct StartCollectionScanRequest {
    pub area_id: Uuid,
    pub area_qr_code: Option<String>,
    pub start_photo_key: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompleteCollectionScanRequest {
    pub completion_photo_key: String,
    pub estimated_volume: EstimatedVolume,
    pub volume_liters: Option<i32>,
    pub dominant_category: Option<WasteCategory>,
    pub area_qr_code: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CollectionScanResponse {
    pub id: Uuid,
    pub area_id: Uuid,
    pub user_id: Uuid,
    pub started_at: DateTime<FixedOffset>,
    pub start_photo_key: String,
    pub completed_at: Option<DateTime<FixedOffset>>,
    pub completion_photo_key: Option<String>,
    pub estimated_volume: Option<EstimatedVolume>,
    pub volume_liters: Option<i32>,
    pub dominant_category: Option<WasteCategory>,
    pub status: CollectionStatus,
}

impl CollectionScanResponse {
    pub fn from_scan(scan: &CollectionScan, media: &MediaUrl) -> Self {
        Self {
            id: scan.id,
            area_id: scan.area_id,
            user_id: scan.user_id,
            started_at: to_wib(scan.started_at),
            start_photo_key: media.public_url(&scan.start_photo_key),
            completed_at: scan.completed_at.map(to_wib),
            completion_photo_key: scan
                .completion_photo_key
                .as_deref()
                .map(|key| media.public_url(key)),
            estimated_volume: scan.estimated_volume,
            volume_liters: scan.volume_liters,
            dominant_category: scan.dominant_category,
            status: scan.status,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CollectionScanEnvelope {
    pub data: CollectionScanResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ActiveCollectionScanEnvelope {
    pub data: Option<CollectionScanResponse>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CollectionScanListResponse {
    pub data: Vec<CollectionScanResponse>,
    pub meta: PageMeta,
}
