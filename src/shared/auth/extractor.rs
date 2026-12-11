use std::future::{Ready, ready};

use actix_web::{FromRequest, HttpRequest, dev::Payload, http::header, web};
use uuid::Uuid;

use crate::shared::auth::jwt;
use crate::shared::error::AppError;
use crate::shared::role::Role;
use crate::state::AppState;

/// The authenticated caller, resolved from the Bearer token only.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub user_id: Uuid,
    pub role: Role,
    pub area_id: Option<Uuid>,
    pub token_id: String,
}

impl CurrentUser {
    pub fn require_role(&self, role: Role) -> Result<(), AppError> {
        if self.role == role {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    pub fn require_one_of(&self, roles: &[Role]) -> Result<(), AppError> {
        if roles.contains(&self.role) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    pub fn require_admin(&self) -> Result<(), AppError> {
        self.require_role(Role::Admin)
    }

    /// Area-scoped roles may only touch their own Area (403, never 404).
    pub fn require_area(&self, area_id: Uuid) -> Result<(), AppError> {
        match self.area_id {
            Some(own) if own == area_id => Ok(()),
            _ => Err(AppError::Forbidden),
        }
    }

    pub fn extract(req: &HttpRequest) -> Result<Self, AppError> {
        let state = req.app_data::<web::Data<AppState>>().ok_or_else(|| {
            tracing::error!("AppState is missing from request data");
            AppError::Unexpected(anyhow::anyhow!("application state is not configured"))
        })?;

        let header = req
            .headers()
            .get(header::AUTHORIZATION)
            .ok_or(AppError::Unauthorized)?;
        let header = header.to_str().map_err(|_| AppError::Unauthorized)?;
        let token = header
            .strip_prefix("Bearer ")
            .ok_or(AppError::Unauthorized)?;

        // Phase 3 adds the database checks (active account, profile completion).
        let claims = jwt::decode_token(token, &state.settings.jwt_secret)?;

        Ok(Self {
            user_id: claims.user_id()?,
            role: claims.role,
            area_id: claims.area_id,
            token_id: claims.jti,
        })
    }
}

impl FromRequest for CurrentUser {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready(Self::extract(req))
    }
}
