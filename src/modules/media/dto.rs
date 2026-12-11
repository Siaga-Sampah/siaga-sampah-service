use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::media::domain::Media;
use crate::shared::media::MediaUrl;

#[derive(Debug, ToSchema)]
pub struct MediaUploadRequest {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MediaResponse {
    pub id: Uuid,
    pub key: String,
    pub url: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub original_name: Option<String>,
}

impl MediaResponse {
    pub fn from_media(media: &Media, urls: &MediaUrl) -> Self {
        Self {
            id: media.id,
            key: media.object_key.clone(),
            url: urls.public_url(&media.object_key),
            content_type: media.content_type.clone(),
            size_bytes: media.size_bytes,
            original_name: media.original_name.clone(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MediaEnvelope {
    pub data: MediaResponse,
}
