use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::identity::domain::{Identity, Profile};
use crate::shared::media::MediaUrl;
use crate::shared::patch::double_option;
use crate::shared::role::Role;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct AdminLoginRequest {
    #[validate(email)]
    pub email: Option<String>,
    pub phone: Option<String>,
    #[validate(length(min = 1, message = "Password wajib diisi."))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct QrLoginRequest {
    #[validate(length(min = 1, message = "Kode QR wajib diisi."))]
    pub qr_code: String,
    pub role: Role,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProfileRequest {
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
pub struct UserResponse {
    pub id: Uuid,
    pub role: Role,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub active: bool,
    pub profile: ProfileResponse,
    pub profile_complete: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(untagged)]
pub enum ProfileResponse {
    Admin(AdminProfileResponse),
    Leader(LeaderProfileResponse),
    Resident(ResidentProfileResponse),
    Collector(CollectorProfileResponse),
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminProfileResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LeaderProfileResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub area_id: Uuid,
    pub login_qr_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResidentProfileResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub area_id: Uuid,
    pub login_qr_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
    pub address: Option<String>,
    pub family_count: i16,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CollectorProfileResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub area_id: Uuid,
    pub login_qr_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminLoginData {
    pub user: UserResponse,
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminLoginResponse {
    pub data: AdminLoginData,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QrLoginData {
    pub user: UserResponse,
    pub is_new_user: bool,
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QrLoginResponse {
    pub data: QrLoginData,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserEnvelope {
    pub data: UserResponse,
}

impl UserResponse {
    pub fn from_identity(identity: &Identity, media: &MediaUrl) -> Self {
        let user_id = identity.user.id;
        let photo_url = |key: &Option<String>| key.as_deref().map(|key| media.public_url(key));

        let profile = match &identity.profile {
            Profile::Admin(profile) => ProfileResponse::Admin(AdminProfileResponse {
                id: profile.id,
                user_id,
                name: profile.name.clone(),
                photo_key: photo_url(&profile.photo_key),
            }),
            Profile::Leader(profile) => ProfileResponse::Leader(LeaderProfileResponse {
                id: profile.id,
                user_id,
                area_id: profile.area_id,
                login_qr_id: profile.login_qr_id,
                name: profile.name.clone(),
                photo_key: photo_url(&profile.photo_key),
            }),
            Profile::Resident(profile) => ProfileResponse::Resident(ResidentProfileResponse {
                id: profile.id,
                user_id,
                area_id: profile.area_id,
                login_qr_id: profile.login_qr_id,
                name: profile.name.clone(),
                photo_key: photo_url(&profile.photo_key),
                address: profile.address.clone(),
                family_count: profile.family_count,
            }),
            Profile::Collector(profile) => ProfileResponse::Collector(CollectorProfileResponse {
                id: profile.id,
                user_id,
                area_id: profile.area_id,
                login_qr_id: profile.login_qr_id,
                name: profile.name.clone(),
                photo_key: photo_url(&profile.photo_key),
            }),
        };

        Self {
            id: user_id,
            role: identity.user.role,
            email: identity.user.email.clone(),
            phone: identity.user.phone.clone(),
            active: identity.user.active,
            profile,
            profile_complete: identity.profile_complete(),
        }
    }
}
