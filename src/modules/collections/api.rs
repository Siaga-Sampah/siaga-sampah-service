use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::domain::CollectionStatus;
use super::dto::{
    ActiveCollectionScanEnvelope, ActiveCollectionScanQuery, CollectionScanEnvelope,
    CollectionScanListResponse, CompleteCollectionScanRequest, ListCollectionScansQuery,
    StartCollectionScanRequest,
};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/collection-scans")
            .service(web::resource("/active").route(web::get().to(active_collection_scan)))
            .service(web::resource("/start").route(web::post().to(start_collection_scan)))
            .service(web::resource("").route(web::get().to(list_collection_scans)))
            .service(
                web::resource("/{id}/complete").route(web::post().to(complete_collection_scan)),
            ),
    );
}

#[utoipa::path(
    get,
    path = "/v1/collection-scans",
    tag = "collection-scans",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Uuid, Query, description = "Area id (non-admin restricted to own Area)"),
        ("date" = Option<NaiveDate>, Query, description = "Filters completed_at when present, else started_at"),
        ("status" = Option<CollectionStatus>, Query, description = "in_progress/completed"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Scan proofs, newest started first", body = CollectionScanListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Role not allowed or other Area", body = ErrorEnvelope)
    )
)]
pub async fn list_collection_scans(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ListCollectionScansQuery>,
) -> Result<web::Json<CollectionScanListResponse>, AppError> {
    Ok(web::Json(
        service::list(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/collection-scans/active",
    tag = "collection-scans",
    security(("bearer_auth" = [])),
    params(("area_id" = Option<Uuid>, Query, description = "Defaults to the Collector's Area")),
    responses(
        (status = 200, description = "Active scan or null", body = ActiveCollectionScanEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Collector only or other Area", body = ErrorEnvelope)
    )
)]
pub async fn active_collection_scan(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ActiveCollectionScanQuery>,
) -> Result<web::Json<ActiveCollectionScanEnvelope>, AppError> {
    Ok(web::Json(
        service::active(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/v1/collection-scans/start",
    tag = "collection-scans",
    security(("bearer_auth" = [])),
    request_body = StartCollectionScanRequest,
    responses(
        (status = 201, description = "01 Mulai recorded", body = CollectionScanEnvelope),
        (status = 400, description = "Validation error or QR/Area mismatch", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Collector only or other Area", body = ErrorEnvelope),
        (status = 404, description = "Area unknown", body = ErrorEnvelope),
        (status = 409, description = "In-progress scan already exists", body = ErrorEnvelope)
    )
)]
pub async fn start_collection_scan(
    state: web::Data<AppState>,
    active: ActiveUser,
    payload: web::Json<StartCollectionScanRequest>,
) -> Result<HttpResponse, AppError> {
    let scan = service::start(&state, &active, payload.into_inner()).await?;
    Ok(HttpResponse::Created().json(CollectionScanEnvelope { data: scan }))
}

#[utoipa::path(
    post,
    path = "/v1/collection-scans/{id}/complete",
    tag = "collection-scans",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Collection scan id")),
    request_body = CompleteCollectionScanRequest,
    responses(
        (status = 200, description = "02 Selesai recorded", body = CollectionScanEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Collector only or scan outside scope", body = ErrorEnvelope),
        (status = 404, description = "Scan unknown", body = ErrorEnvelope),
        (status = 409, description = "Scan already completed", body = ErrorEnvelope)
    )
)]
pub async fn complete_collection_scan(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
    payload: web::Json<CompleteCollectionScanRequest>,
) -> Result<web::Json<CollectionScanEnvelope>, AppError> {
    let scan = service::complete(&state, &active, id.into_inner(), payload.into_inner()).await?;
    Ok(web::Json(CollectionScanEnvelope { data: scan }))
}
