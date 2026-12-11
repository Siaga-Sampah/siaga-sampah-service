use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::handovers::domain::{CashHandover, HandoverStatus};
use crate::shared::clock::to_wib;
use crate::shared::media::MediaUrl;
use crate::shared::response::PageMeta;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ListHandoversQuery {
    pub area_id: Uuid,
    pub status: Option<HandoverStatus>,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PendingHandoversQuery {
    pub area_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateHandoverRequest {
    pub area_id: Uuid,
    pub recipient_id: Uuid,
    pub amount: i32,
    pub proof_photo_key: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HandoverResponse {
    pub id: Uuid,
    pub area_id: Uuid,
    pub giver_id: Uuid,
    pub recipient_id: Uuid,
    pub amount: i32,
    pub proof_photo_key: String,
    pub status: HandoverStatus,
    pub submitted_at: DateTime<FixedOffset>,
    pub confirmed_at: Option<DateTime<FixedOffset>>,
}

impl HandoverResponse {
    pub fn from_handover(handover: &CashHandover, media: &MediaUrl) -> Self {
        Self {
            id: handover.id,
            area_id: handover.area_id,
            giver_id: handover.giver_id,
            recipient_id: handover.recipient_id,
            amount: handover.amount,
            proof_photo_key: media.public_url(&handover.proof_photo_key),
            status: handover.status,
            submitted_at: to_wib(handover.submitted_at),
            confirmed_at: handover.confirmed_at.map(to_wib),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HandoverEnvelope {
    pub data: HandoverResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PendingHandoverEnvelope {
    pub data: Option<HandoverResponse>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HandoverListResponse {
    pub data: Vec<HandoverResponse>,
    pub meta: PageMeta,
}
