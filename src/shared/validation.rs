use crate::shared::error::AppError;

/// Builds the documented `validation_error` envelope for a single field.
pub fn validation_error(field: &str, message: impl Into<String>) -> AppError {
    AppError::Validation {
        message: "Data yang dikirim tidak valid.".to_owned(),
        details: Some(serde_json::json!({ field: [message.into()] })),
    }
}
