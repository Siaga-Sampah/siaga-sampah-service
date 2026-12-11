use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Resident {
    /// `user_residents.id` (profile id).
    pub id: Uuid,
    /// `users.id` (used by every endpoint path).
    pub user_id: Uuid,
    pub area_id: Uuid,
    pub login_qr_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
    pub address: Option<String>,
    pub family_count: i16,
    pub created_at: DateTime<Utc>,
}
