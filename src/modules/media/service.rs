use actix_multipart::{Multipart, MultipartError};
use futures_util::StreamExt;
use uuid::Uuid;

use crate::shared::error::AppError;
use crate::shared::validation::{validate_storage_key, validation_error};
use crate::state::AppState;

use super::dto::MediaResponse;
use super::repository::{self, NewMedia};

pub const MAX_MEDIA_BYTES: usize = 2 * 1024 * 1024;

pub async fn upload(state: &AppState, mut payload: Multipart) -> Result<MediaResponse, AppError> {
    while let Some(item) = payload.next().await {
        let mut field = item.map_err(multipart_error)?;

        if field.name() != Some("file") {
            while let Some(chunk) = field.next().await {
                chunk.map_err(multipart_error)?;
            }
            continue;
        }

        let content_type = field
            .content_type()
            .map(ToString::to_string)
            .unwrap_or_default();
        let extension = match content_type.as_str() {
            "image/jpeg" | "image/jpg" => "jpg",
            "image/png" => "png",
            _ => {
                return Err(validation_error(
                    "file",
                    "Format file harus JPG, JPEG, atau PNG.",
                ));
            }
        };

        let filename = field
            .content_disposition()
            .and_then(|value| value.get_filename())
            .map(str::to_owned);

        if let Some(filename) = &filename {
            let extension = filename
                .rsplit('.')
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let extension = if extension == "jpeg" {
                "jpg".to_owned()
            } else {
                extension
            };
            if extension
                != match content_type.as_str() {
                    "image/png" => "png",
                    _ => "jpg",
                }
            {
                return Err(validation_error("file", "Ekstensi file tidak sesuai."));
            }
        }

        let mut bytes = Vec::new();
        while let Some(chunk) = field.next().await {
            let chunk = chunk.map_err(multipart_error)?;
            if bytes.len() + chunk.len() > MAX_MEDIA_BYTES {
                return Err(validation_error("file", "Ukuran file maksimal 2 MB."));
            }
            bytes.extend_from_slice(&chunk);
        }

        if bytes.is_empty() {
            return Err(validation_error("file", "File tidak boleh kosong."));
        }

        let storage = state.storage.as_ref().ok_or_else(|| {
            tracing::error!("media storage is not configured");
            AppError::Unexpected(anyhow::anyhow!("media storage is not configured"))
        })?;

        let object_key = format!("media/{}.{}", Uuid::new_v4(), extension);
        storage
            .put(&object_key, bytes.clone(), &content_type)
            .await?;

        let media = repository::insert(
            &state.pool,
            &NewMedia {
                object_key: &object_key,
                original_name: filename.as_deref(),
                content_type: &content_type,
                size_bytes: bytes.len() as i64,
            },
        )
        .await?;

        return Ok(MediaResponse::from_media(&media, &state.media));
    }

    Err(validation_error("file", "File wajib diunggah."))
}

pub async fn download(state: &AppState, key: &str) -> Result<(String, Vec<u8>), AppError> {
    let key = validate_storage_key("key", key)?;
    let media = repository::find_by_key(&state.pool, &key)
        .await?
        .ok_or(AppError::NotFound)?;

    let storage = state.storage.as_ref().ok_or_else(|| {
        tracing::error!("media storage is not configured");
        AppError::Unexpected(anyhow::anyhow!("media storage is not configured"))
    })?;
    let bytes = storage.get(&key).await?;

    Ok((media.content_type, bytes))
}

fn multipart_error(error: MultipartError) -> AppError {
    validation_error("file", error.to_string())
}
