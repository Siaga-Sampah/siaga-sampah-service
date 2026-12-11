use actix_web::{HttpResponse, web};

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::dto::{
    AdminLoginRequest, AdminLoginResponse, QrLoginRequest, QrLoginResponse, UpdateProfileRequest,
    UserEnvelope,
};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/auth")
            .service(web::resource("/admin/login").route(web::post().to(admin_login)))
            .service(web::resource("/qr/login").route(web::post().to(qr_login)))
            .service(
                web::resource("/me")
                    .route(web::get().to(get_me))
                    .route(web::patch().to(update_me)),
            )
            .service(web::resource("/logout").route(web::post().to(logout))),
    );
}

#[utoipa::path(
    post,
    path = "/v1/auth/admin/login",
    tag = "auth",
    request_body = AdminLoginRequest,
    responses(
        (status = 200, description = "Admin signed in", body = AdminLoginResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Wrong credentials", body = ErrorEnvelope),
        (status = 403, description = "Inactive account", body = ErrorEnvelope),
        (status = 404, description = "Admin account missing", body = ErrorEnvelope)
    )
)]
pub async fn admin_login(
    state: web::Data<AppState>,
    payload: web::Json<AdminLoginRequest>,
) -> Result<web::Json<AdminLoginResponse>, AppError> {
    let data = service::admin_login(&state, payload.into_inner()).await?;
    Ok(web::Json(AdminLoginResponse { data }))
}

#[utoipa::path(
    post,
    path = "/v1/auth/qr/login",
    tag = "auth",
    request_body = QrLoginRequest,
    responses(
        (status = 200, description = "Role signed in", body = QrLoginResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Wrong QR type or admin role", body = ErrorEnvelope),
        (status = 403, description = "Inactive account", body = ErrorEnvelope),
        (status = 404, description = "QR not assigned", body = ErrorEnvelope)
    )
)]
pub async fn qr_login(
    state: web::Data<AppState>,
    payload: web::Json<QrLoginRequest>,
) -> Result<web::Json<QrLoginResponse>, AppError> {
    let data = service::qr_login(&state, payload.into_inner()).await?;
    Ok(web::Json(QrLoginResponse { data }))
}

#[utoipa::path(
    get,
    path = "/v1/auth/me",
    tag = "auth",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Current user", body = UserEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Inactive account", body = ErrorEnvelope)
    )
)]
pub async fn get_me(
    state: web::Data<AppState>,
    active: ActiveUser,
) -> Result<web::Json<UserEnvelope>, AppError> {
    Ok(web::Json(UserEnvelope {
        data: service::get_me(&active, &state.media),
    }))
}

#[utoipa::path(
    patch,
    path = "/v1/auth/me",
    tag = "auth",
    security(("bearer_auth" = [])),
    request_body = UpdateProfileRequest,
    responses(
        (status = 200, description = "Updated profile", body = UserEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Inactive account", body = ErrorEnvelope)
    )
)]
pub async fn update_me(
    state: web::Data<AppState>,
    active: ActiveUser,
    payload: web::Json<UpdateProfileRequest>,
) -> Result<web::Json<UserEnvelope>, AppError> {
    let data = service::update_me(&state, &active, payload.into_inner()).await?;
    Ok(web::Json(UserEnvelope { data }))
}

#[utoipa::path(
    post,
    path = "/v1/auth/logout",
    tag = "auth",
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Logged out"),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope)
    )
)]
pub async fn logout(_current: ActiveUser) -> HttpResponse {
    // OQ-023: the MVP only clears the token client-side; no persistent revocation record yet.
    HttpResponse::NoContent().finish()
}
