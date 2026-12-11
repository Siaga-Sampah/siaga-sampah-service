use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::dto::{
    CreateResidentRequest, ListResidentsQuery, ResidentEnvelope, ResidentListResponse,
    UpdateResidentRequest,
};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/residents")
            .service(
                web::resource("")
                    .route(web::get().to(list_residents))
                    .route(web::post().to(create_resident)),
            )
            .service(
                web::resource("/{user_id}")
                    .route(web::get().to(get_resident))
                    .route(web::patch().to(update_resident))
                    .route(web::delete().to(delete_resident)),
            ),
    );
}

#[utoipa::path(
    get,
    path = "/v1/residents",
    tag = "residents",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Uuid, Query, description = "Leader's own Area id"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100"),
        ("search" = Option<String>, Query, description = "Search name/address")
    ),
    responses(
        (status = 200, description = "Residents sorted by name", body = ResidentListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only / other Area", body = ErrorEnvelope)
    )
)]
pub async fn list_residents(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ListResidentsQuery>,
) -> Result<web::Json<ResidentListResponse>, AppError> {
    Ok(web::Json(
        service::list(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/residents/{user_id}",
    tag = "residents",
    security(("bearer_auth" = [])),
    params(("user_id" = Uuid, Path, description = "users.id of the resident")),
    responses(
        (status = 200, description = "Resident profile", body = ResidentEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only / other Area", body = ErrorEnvelope),
        (status = 404, description = "Unknown resident", body = ErrorEnvelope)
    )
)]
pub async fn get_resident(
    state: web::Data<AppState>,
    active: ActiveUser,
    user_id: web::Path<Uuid>,
) -> Result<web::Json<ResidentEnvelope>, AppError> {
    let resident = service::get(&state, &active, user_id.into_inner()).await?;
    Ok(web::Json(ResidentEnvelope { data: resident }))
}

#[utoipa::path(
    post,
    path = "/v1/residents",
    tag = "residents",
    security(("bearer_auth" = [])),
    request_body = CreateResidentRequest,
    responses(
        (status = 201, description = "Resident account + login QR created", body = ResidentEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only / other Area", body = ErrorEnvelope),
        (status = 404, description = "Area unknown", body = ErrorEnvelope)
    )
)]
pub async fn create_resident(
    state: web::Data<AppState>,
    active: ActiveUser,
    payload: web::Json<CreateResidentRequest>,
) -> Result<HttpResponse, AppError> {
    let resident = service::create(&state, &active, payload.into_inner()).await?;
    Ok(HttpResponse::Created().json(ResidentEnvelope { data: resident }))
}

#[utoipa::path(
    patch,
    path = "/v1/residents/{user_id}",
    tag = "residents",
    security(("bearer_auth" = [])),
    params(("user_id" = Uuid, Path, description = "users.id of the resident")),
    request_body = UpdateResidentRequest,
    responses(
        (status = 200, description = "Resident updated", body = ResidentEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only / other Area", body = ErrorEnvelope),
        (status = 404, description = "Unknown resident", body = ErrorEnvelope)
    )
)]
pub async fn update_resident(
    state: web::Data<AppState>,
    active: ActiveUser,
    user_id: web::Path<Uuid>,
    payload: web::Json<UpdateResidentRequest>,
) -> Result<web::Json<ResidentEnvelope>, AppError> {
    let resident =
        service::update(&state, &active, user_id.into_inner(), payload.into_inner()).await?;
    Ok(web::Json(ResidentEnvelope { data: resident }))
}

#[utoipa::path(
    delete,
    path = "/v1/residents/{user_id}",
    tag = "residents",
    security(("bearer_auth" = [])),
    params(("user_id" = Uuid, Path, description = "users.id of the resident")),
    responses(
        (status = 204, description = "Resident soft-deleted"),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only / other Area", body = ErrorEnvelope),
        (status = 404, description = "Unknown resident", body = ErrorEnvelope),
        (status = 409, description = "Resident still referenced", body = ErrorEnvelope)
    )
)]
pub async fn delete_resident(
    state: web::Data<AppState>,
    active: ActiveUser,
    user_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    service::delete(&state, &active, user_id.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}
