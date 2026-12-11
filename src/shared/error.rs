use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("configuration error: {0}")]
    Configuration(#[from] config::ConfigError),

    #[error("{message}")]
    Validation {
        message: String,
        details: Option<serde_json::Value>,
    },

    #[error("Sesi tidak valid atau sudah berakhir.")]
    Unauthorized,

    #[error("{message}")]
    AuthError { message: String },

    #[error("Anda tidak memiliki akses.")]
    Forbidden,

    #[error("Data tidak ditemukan.")]
    NotFound,

    #[error("{message}")]
    Conflict { message: String },

    #[error("Kuota pengajuan untuk tanggal tersebut sudah penuh.")]
    QuotaExceeded,

    #[error("unexpected error: {0}")]
    Unexpected(#[from] anyhow::Error),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation { .. } => "validation_error",
            Self::Unauthorized => "unauthorized",
            Self::AuthError { .. } => "auth_error",
            Self::Forbidden => "permission_denied",
            Self::NotFound => "not_found",
            Self::Conflict { .. } => "conflict",
            Self::QuotaExceeded => "quota_exceeded",
            Self::Database(_)
            | Self::Migration(_)
            | Self::Configuration(_)
            | Self::Unexpected(_) => "unexpected_error",
        }
    }

    pub fn status(&self) -> StatusCode {
        match self {
            Self::Validation { .. } => StatusCode::BAD_REQUEST,
            Self::Unauthorized | Self::AuthError { .. } => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict { .. } => StatusCode::CONFLICT,
            Self::QuotaExceeded => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Database(_)
            | Self::Migration(_)
            | Self::Configuration(_)
            | Self::Unexpected(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn public_message(&self) -> String {
        match self {
            Self::Database(_)
            | Self::Migration(_)
            | Self::Configuration(_)
            | Self::Unexpected(_) => "Terjadi kesalahan pada server.".to_owned(),
            other => other.to_string(),
        }
    }

    fn public_details(&self) -> Option<serde_json::Value> {
        match self {
            Self::Validation { details, .. } => details.clone(),
            _ => None,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    #[schema(value_type = Option<Object>)]
    pub details: Option<serde_json::Value>,
    pub trace_id: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        self.status()
    }

    fn error_response(&self) -> HttpResponse {
        if self.status().is_server_error() {
            tracing::error!(error = %self, "request failed");
        }

        let trace_id =
            crate::shared::trace::current().unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

        HttpResponse::build(self.status()).json(ErrorEnvelope {
            error: ErrorBody {
                code: self.code().to_owned(),
                message: self.public_message(),
                details: self.public_details(),
                trace_id,
            },
        })
    }
}

impl From<validator::ValidationErrors> for AppError {
    fn from(errors: validator::ValidationErrors) -> Self {
        let mut details = serde_json::Map::new();

        for (field, field_errors) in errors.field_errors() {
            let messages = field_errors
                .iter()
                .map(|error| {
                    error
                        .message
                        .as_ref()
                        .map_or_else(|| error.code.to_string(), ToString::to_string)
                })
                .collect::<Vec<_>>();
            details.insert(field.to_string(), serde_json::json!(messages));
        }

        Self::Validation {
            message: "Data yang dikirim tidak valid.".to_owned(),
            details: Some(serde_json::Value::Object(details)),
        }
    }
}

#[cfg(test)]
mod tests {
    use actix_web::{ResponseError as _, body::to_bytes, http::StatusCode};
    use validator::Validate as _;

    use super::AppError;
    use crate::shared::pagination::PaginationQuery;

    #[actix_web::test]
    async fn not_found_uses_the_error_envelope() {
        let response = AppError::NotFound.error_response();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let body = to_bytes(response.into_body()).await.expect("body");
        let json: serde_json::Value = serde_json::from_slice(&body).expect("json");

        assert_eq!(json["error"]["code"], "not_found");
        assert!(json["error"]["trace_id"].is_string());
    }

    #[test]
    fn validation_errors_map_to_details() {
        let invalid = PaginationQuery {
            page: 0,
            per_page: 101,
        };
        let errors = invalid.validate().expect_err("must be invalid");
        let error = AppError::from(errors);

        assert_eq!(error.code(), "validation_error");
        assert_eq!(error.status(), StatusCode::BAD_REQUEST);

        match error {
            AppError::Validation { details, .. } => {
                let details = details.expect("details");
                assert!(details["page"].is_array());
                assert!(details["per_page"].is_array());
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }
}
