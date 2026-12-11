use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::dto::{
    AreaCreatedEnvelope, AreaEnvelope, AreaListResponse, AreaValidationEnvelope, CreateAreaRequest,
    ListAreasQuery, UpdateAreaRequest, ValidateAreaQuery,
};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/areas")
            .service(web::resource("/validate").route(web::get().to(validate_area)))
            .service(
                web::resource("")
                    .route(web::get().to(list_areas))
                    .route(web::post().to(create_area)),
            )
            .service(
                web::resource("/{id}")
                    .route(web::get().to(get_area))
                    .route(web::patch().to(update_area))
                    .route(web::delete().to(delete_area)),
            )
            .service(
                web::resource("/{id}/qr/regenerate").route(web::post().to(regenerate_area_qr)),
            ),
    );
}

#[utoipa::path(
    get,
    path = "/v1/areas",
    tag = "areas",
    security(("bearer_auth" = [])),
    params(
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100"),
        ("search" = Option<String>, Query, description = "Search RT/RW/Kelurahan/Kecamatan/Kota"),
        ("active" = Option<bool>, Query, description = "Filter by active flag")
    ),
    responses(
        (status = 200, description = "Paginated Area list", body = AreaListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin only", body = ErrorEnvelope)
    )
)]
pub async fn list_areas(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ListAreasQuery>,
) -> Result<web::Json<AreaListResponse>, AppError> {
    Ok(web::Json(
        service::list(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/areas/{id}",
    tag = "areas",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Area id")),
    responses(
        (status = 200, description = "Area detail", body = AreaEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin only", body = ErrorEnvelope),
        (status = 404, description = "Area not found", body = ErrorEnvelope)
    )
)]
pub async fn get_area(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<web::Json<AreaEnvelope>, AppError> {
    let area = service::get(&state, &active, id.into_inner()).await?;
    Ok(web::Json(AreaEnvelope { data: area }))
}

#[utoipa::path(
    get,
    path = "/v1/areas/validate",
    tag = "areas",
    security(("bearer_auth" = [])),
    params(("qr_code" = String, Query, description = "Scanned area QR payload")),
    responses(
        (status = 200, description = "Validation result (valid true/false)", body = AreaValidationEnvelope),
        (status = 400, description = "Malformed QR", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin only", body = ErrorEnvelope)
    )
)]
pub async fn validate_area(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ValidateAreaQuery>,
) -> Result<web::Json<AreaValidationEnvelope>, AppError> {
    let result = service::validate(&state, &active, &query.qr_code).await?;
    Ok(web::Json(AreaValidationEnvelope { data: result }))
}

#[utoipa::path(
    post,
    path = "/v1/areas",
    tag = "areas",
    security(("bearer_auth" = [])),
    request_body = CreateAreaRequest,
    responses(
        (status = 201, description = "Area created with Leader/Collector login QRs", body = AreaCreatedEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin only", body = ErrorEnvelope),
        (status = 409, description = "Duplicate Area address", body = ErrorEnvelope)
    )
)]
pub async fn create_area(
    state: web::Data<AppState>,
    active: ActiveUser,
    payload: web::Json<CreateAreaRequest>,
) -> Result<HttpResponse, AppError> {
    let area = service::create(&state, &active, payload.into_inner()).await?;
    Ok(HttpResponse::Created().json(AreaCreatedEnvelope { data: area }))
}

#[utoipa::path(
    patch,
    path = "/v1/areas/{id}",
    tag = "areas",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Area id")),
    request_body = UpdateAreaRequest,
    responses(
        (status = 200, description = "Area updated", body = AreaEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin only", body = ErrorEnvelope),
        (status = 404, description = "Area not found", body = ErrorEnvelope),
        (status = 409, description = "Duplicate Area address", body = ErrorEnvelope)
    )
)]
pub async fn update_area(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
    payload: web::Json<UpdateAreaRequest>,
) -> Result<web::Json<AreaEnvelope>, AppError> {
    let area = service::update(&state, &active, id.into_inner(), payload.into_inner()).await?;
    Ok(web::Json(AreaEnvelope { data: area }))
}

#[utoipa::path(
    delete,
    path = "/v1/areas/{id}",
    tag = "areas",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Area id")),
    responses(
        (status = 204, description = "Area soft-deleted"),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin only", body = ErrorEnvelope),
        (status = 404, description = "Area not found", body = ErrorEnvelope),
        (status = 409, description = "Area still has references", body = ErrorEnvelope)
    )
)]
pub async fn delete_area(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    service::delete(&state, &active, id.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}

#[utoipa::path(
    post,
    path = "/v1/areas/{id}/qr/regenerate",
    tag = "areas",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Area id")),
    responses(
        (status = 200, description = "Area QR regenerated", body = AreaEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin only", body = ErrorEnvelope),
        (status = 404, description = "Area not found", body = ErrorEnvelope)
    )
)]
pub async fn regenerate_area_qr(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<web::Json<AreaEnvelope>, AppError> {
    let area = service::regenerate_qr(&state, &active, id.into_inner()).await?;
    Ok(web::Json(AreaEnvelope { data: area }))
}
