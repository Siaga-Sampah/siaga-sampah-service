use crate::config::Settings;
use crate::shared::error::AppError;
use crate::shared::validation::{validate_storage_key, validation_error};

/// Converts between the full media URLs used on the wire and the storage keys kept in the DB.
#[derive(Debug, Clone)]
pub struct MediaUrl {
    base: String,
}

impl MediaUrl {
    pub fn new(base: impl Into<String>) -> Self {
        let mut base = base.into();
        while base.ends_with('/') {
            base.pop();
        }
        Self { base }
    }

    pub fn from_settings(settings: &Settings) -> Self {
        let base = settings
            .public_base_url
            .clone()
            .unwrap_or_else(|| format!("http://{}:{}", settings.app_host, settings.app_port));
        Self::new(base)
    }

    pub fn public_url(&self, key: &str) -> String {
        format!("{}/v1/medias/{}", self.base, key.trim_start_matches('/'))
    }

    /// Accepts the canonical full URL (or a legacy bare key) and returns the DB storage key.
    pub fn storage_key(&self, field: &str, value: &str) -> Result<String, AppError> {
        let value = value.trim();

        if value.is_empty() {
            return Err(validation_error(field, "URL media wajib diisi."));
        }

        let key = if value.starts_with("http://") || value.starts_with("https://") {
            let prefix = format!("{}/v1/medias/", self.base);
            value.strip_prefix(&prefix).ok_or_else(|| {
                validation_error(field, "URL media tidak dikenali oleh layanan ini.")
            })?
        } else {
            value
        };

        validate_storage_key(field, key)
    }
}

#[cfg(test)]
mod tests {
    use super::MediaUrl;

    const BASE: &str = "http://127.0.0.1:8080";

    #[test]
    fn builds_public_urls() {
        let media = MediaUrl::new(format!("{BASE}/"));
        assert_eq!(
            media.public_url("media/abc.jpg"),
            "http://127.0.0.1:8080/v1/medias/media/abc.jpg"
        );
    }

    #[test]
    fn accepts_a_full_url_or_a_legacy_key() {
        let media = MediaUrl::new(BASE);
        let url = media.public_url("media/abc.jpg");

        assert_eq!(
            media.storage_key("photo_key", &url).expect("url"),
            "media/abc.jpg"
        );
        assert_eq!(
            media
                .storage_key("photo_key", "media/abc.jpg")
                .expect("key"),
            "media/abc.jpg"
        );
    }

    #[test]
    fn rejects_foreign_urls() {
        let media = MediaUrl::new(BASE);
        assert!(
            media
                .storage_key("photo_key", "https://example.com/v1/medias/media/abc.jpg")
                .is_err()
        );
    }
}
