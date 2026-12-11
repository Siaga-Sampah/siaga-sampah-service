use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Area {
    pub id: Uuid,
    pub area_qr_id: Uuid,
    pub rt_no: String,
    pub rw_no: String,
    pub sub_district: String,
    pub district: String,
    pub city: String,
    pub active: bool,
    pub created_at: DateTime<Utc>,
}

/// Validated values for creating or updating an Area.
#[derive(Debug, Clone)]
pub struct AreaFields {
    pub rt_no: String,
    pub rw_no: String,
    pub sub_district: String,
    pub district: String,
    pub city: String,
}
