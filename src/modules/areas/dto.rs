use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::areas::domain::Area;
use crate::shared::clock::to_wib;
use crate::shared::pagination::PaginationQuery;
use crate::shared::response::PageMeta;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ListAreasQuery {
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
    pub search: Option<String>,
    pub active: Option<bool>,
}

impl ListAreasQuery {
    pub fn pagination(&self) -> PaginationQuery {
        PaginationQuery {
            page: self.page,
            per_page: self.per_page,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ValidateAreaQuery {
    pub qr_code: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateAreaRequest {
    #[validate(length(min = 1, max = 10, message = "RT wajib diisi."))]
    pub rt_no: String,
    #[validate(length(min = 1, max = 10, message = "RW wajib diisi."))]
    pub rw_no: String,
    #[validate(length(min = 1, max = 100, message = "Kelurahan wajib diisi."))]
    pub sub_district: String,
    #[validate(length(min = 1, max = 100, message = "Kecamatan wajib diisi."))]
    pub district: String,
    #[validate(length(min = 1, max = 100, message = "Kota wajib diisi."))]
    pub city: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateAreaRequest {
    #[validate(length(min = 1, max = 10, message = "RT tidak boleh kosong."))]
    pub rt_no: Option<String>,
    #[validate(length(min = 1, max = 10, message = "RW tidak boleh kosong."))]
    pub rw_no: Option<String>,
    #[validate(length(min = 1, max = 100, message = "Kelurahan tidak boleh kosong."))]
    pub sub_district: Option<String>,
    #[validate(length(min = 1, max = 100, message = "Kecamatan tidak boleh kosong."))]
    pub district: Option<String>,
    #[validate(length(min = 1, max = 100, message = "Kota tidak boleh kosong."))]
    pub city: Option<String>,
    pub active: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaResponse {
    pub id: Uuid,
    pub area_qr_id: Uuid,
    pub rt_no: String,
    pub rw_no: String,
    pub sub_district: String,
    pub district: String,
    pub city: String,
    pub active: bool,
    pub created_at: DateTime<FixedOffset>,
}

impl From<&Area> for AreaResponse {
    fn from(area: &Area) -> Self {
        Self {
            id: area.id,
            area_qr_id: area.area_qr_id,
            rt_no: area.rt_no.clone(),
            rw_no: area.rw_no.clone(),
            sub_district: area.sub_district.clone(),
            district: area.district.clone(),
            city: area.city.clone(),
            active: area.active,
            created_at: to_wib(area.created_at),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaEnvelope {
    pub data: AreaResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaListResponse {
    pub data: Vec<AreaResponse>,
    pub meta: PageMeta,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaCreatedResponse {
    #[serde(flatten)]
    #[schema(inline)]
    pub area: AreaResponse,
    pub leader_login_qr: String,
    pub collector_login_qr: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaCreatedEnvelope {
    pub data: AreaCreatedResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaValidationResponse {
    pub valid: bool,
    pub qr_type: String,
    pub area: Option<AreaResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaValidationEnvelope {
    pub data: AreaValidationResponse,
}
