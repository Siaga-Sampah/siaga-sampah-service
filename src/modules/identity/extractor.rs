use std::{future::Future, pin::Pin};

use actix_web::{FromRequest, HttpRequest, dev::Payload, web};
use uuid::Uuid;

use crate::shared::auth::CurrentUser;
use crate::shared::error::AppError;
use crate::shared::role::Role;
use crate::state::AppState;

use super::domain::Identity;
use super::service;

/// An authenticated, active user with the role profile loaded from the database.
pub struct ActiveUser {
    pub current: CurrentUser,
    pub identity: Identity,
}

impl ActiveUser {
    pub fn user_id(&self) -> Uuid {
        self.identity.user.id
    }

    pub fn role(&self) -> Role {
        self.identity.user.role
    }

    pub fn area_id(&self) -> Option<Uuid> {
        self.identity.area_id()
    }

    pub fn profile_complete(&self) -> bool {
        self.identity.profile_complete()
    }

    /// Business endpoints must call this; `/auth/me` endpoints are the exception.
    pub fn require_profile_complete(&self) -> Result<(), AppError> {
        if self.profile_complete() {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    pub fn require_role(&self, role: Role) -> Result<(), AppError> {
        if self.role() == role {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    pub fn require_one_of(&self, roles: &[Role]) -> Result<(), AppError> {
        if roles.contains(&self.role()) {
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
        match self.area_id() {
            Some(own) if own == area_id => Ok(()),
            _ => Err(AppError::Forbidden),
        }
    }
}

impl FromRequest for ActiveUser {
    type Error = AppError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let current = match CurrentUser::extract(req) {
            Ok(current) => current,
            Err(error) => return Box::pin(async move { Err(error) }),
        };

        let pool = req
            .app_data::<web::Data<AppState>>()
            .map(|state| state.pool.clone());

        Box::pin(async move {
            let pool = pool.ok_or_else(|| {
                tracing::error!("AppState is missing from request data");
                AppError::Unexpected(anyhow::anyhow!("application state is not configured"))
            })?;

            let identity = service::find_by_id(&pool, current.user_id)
                .await?
                .ok_or(AppError::Unauthorized)?;

            if !identity.user.active {
                return Err(AppError::Forbidden);
            }

            Ok(Self { current, identity })
        })
    }
}
