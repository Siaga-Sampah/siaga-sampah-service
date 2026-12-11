use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::residents::domain::Resident;
use crate::shared::clock::to_wib;
use crate::shared::media::MediaUrl;
use crate::shared::pagination::PaginationQuery;
use crate::shared::patch::double_option;
use crate::shared::response::PageMeta;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ListResidentsQuery {
    pub area_id: Uuid,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
    pub search: Option<String>,
}

impl ListResidentsQuery {
    pub fn pagination(&self) -> PaginationQuery {
        PaginationQuery {
            page: self.page,
            per_page: self.per_page,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateResidentRequest {
    pub area_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateResidentRequest {
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>)]
    pub name: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>)]
    pub address: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<i16>)]
    pub family_count: Option<Option<i16>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>)]
    pub photo_key: Option<Option<String>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResidentResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub area_id: Uuid,
    pub login_qr: String,
    pub name: Option<String>,
    pub photo_key: Option<String>,
    pub address: Option<String>,
    pub family_count: i16,
    pub created_at: DateTime<FixedOffset>,
}

impl ResidentResponse {
    pub fn from_resident(resident: &Resident, media: &MediaUrl) -> Self {
        Self {
            id: resident.id,
            user_id: resident.user_id,
            area_id: resident.area_id,
            login_qr: format!("resident:{}", resident.login_qr_id),
            name: resident.name.clone(),
            photo_key: resident
                .photo_key
                .as_deref()
                .map(|key| media.public_url(key)),
            address: resident.address.clone(),
            family_count: resident.family_count,
            created_at: to_wib(resident.created_at),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResidentEnvelope {
    pub data: ResidentResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResidentListResponse {
    pub data: Vec<ResidentResponse>,
    pub meta: PageMeta,
}
