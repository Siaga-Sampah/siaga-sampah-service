use crate::shared::error::AppError;

/// Builds the documented `validation_error` envelope for a single field.
pub fn validation_error(field: &str, message: impl Into<String>) -> AppError {
    AppError::Validation {
        message: "Data yang dikirim tidak valid.".to_owned(),
        details: Some(serde_json::json!({ field: [message.into()] })),
    }
}

/// Validates an object-storage key (filename with extension, optional prefix).
pub fn validate_storage_key(field: &str, value: &str) -> Result<String, AppError> {
    let value = value.trim();

    if value.is_empty() {
        return Err(validation_error(field, "Photo key wajib diisi."));
    }
    if value.chars().count() > 255 {
        return Err(validation_error(field, "Photo key maksimal 255 karakter."));
    }
    if value.starts_with('/') || value.split('/').any(|segment| segment == "..") {
        return Err(validation_error(field, "Photo key tidak valid."));
    }

    let file = value.rsplit('/').next().unwrap_or(value);
    if !file.contains('.') || file.ends_with('.') {
        return Err(validation_error(
            field,
            "Photo key harus menyertakan ekstensi file.",
        ));
    }

    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::validate_storage_key;

    #[test]
    fn accepts_prefixed_image_keys() {
        assert_eq!(
            validate_storage_key("start_photo_key", " proofs/2026-12/arrival-01.jpg ")
                .expect("valid key"),
            "proofs/2026-12/arrival-01.jpg"
        );
    }

    #[test]
    fn rejects_empty_extensionless_and_traversal_keys() {
        assert!(validate_storage_key("start_photo_key", "  ").is_err());
        assert!(validate_storage_key("start_photo_key", "proofs/arrival").is_err());
        assert!(validate_storage_key("start_photo_key", "../secret.jpg").is_err());
        assert!(validate_storage_key("start_photo_key", "/absolute.jpg").is_err());
    }
}
