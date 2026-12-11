use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::domain::PickupStatus;
use super::dto::{
    CountPickupsQuery, CreatePickupRequest, ListPickupsQuery, MinePickupsQuery,
    PickupCountEnvelope, PickupEnvelope, PickupListResponse, RejectPickupRequest,
    TodayPickupsQuery,
};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/pickup-requests")
            .service(web::resource("/mine").route(web::get().to(mine_pickup_requests)))
            .service(web::resource("/today").route(web::get().to(today_pickup_requests)))
            .service(web::resource("/count").route(web::get().to(count_pickup_requests)))
            .service(
                web::resource("")
                    .route(web::get().to(list_pickup_requests))
                    .route(web::post().to(create_pickup_request)),
            )
            .service(web::resource("/{id}/approve").route(web::post().to(approve_pickup_request)))
            .service(web::resource("/{id}/reject").route(web::post().to(reject_pickup_request)))
            .service(
                web::resource("/{id}/complete").route(web::post().to(complete_pickup_request)),
            ),
    );
}

#[utoipa::path(
    get,
    path = "/v1/pickup-requests",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Option<Uuid>, Query, description = "Required for leader; must match own Area"),
        ("status" = Option<PickupStatus>, Query, description = "submitted/scheduled/completed/rejected"),
        ("from" = Option<NaiveDate>, Query, description = "Inclusive pickup_date lower bound (leader defaults to today)"),
        ("to" = Option<NaiveDate>, Query, description = "Inclusive pickup_date upper bound"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Pickups sorted by pickup_date", body = PickupListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin/Leader only or other Area", body = ErrorEnvelope)
    )
)]
pub async fn list_pickup_requests(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ListPickupsQuery>,
) -> Result<web::Json<PickupListResponse>, AppError> {
    Ok(web::Json(
        service::list(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/pickup-requests/mine",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    params(
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Caller's requests, newest pickup first", body = PickupListResponse),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Resident only / incomplete profile", body = ErrorEnvelope)
    )
)]
pub async fn mine_pickup_requests(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<MinePickupsQuery>,
) -> Result<web::Json<PickupListResponse>, AppError> {
    Ok(web::Json(
        service::mine(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/pickup-requests/today",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Option<Uuid>, Query, description = "Defaults to the Collector's Area"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Today's scheduled tasks, oldest created first", body = PickupListResponse),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Collector only / other Area", body = ErrorEnvelope)
    )
)]
pub async fn today_pickup_requests(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<TodayPickupsQuery>,
) -> Result<web::Json<PickupListResponse>, AppError> {
    Ok(web::Json(
        service::today(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/pickup-requests/count",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Uuid, Query, description = "Must match the caller's Area"),
        ("date" = NaiveDate, Query, description = "Pickup date (YYYY-MM-DD)")
    ),
    responses(
        (status = 200, description = "Quota feedback (counts all statuses)", body = PickupCountEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Resident/Leader only or other Area", body = ErrorEnvelope)
    )
)]
pub async fn count_pickup_requests(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<CountPickupsQuery>,
) -> Result<web::Json<PickupCountEnvelope>, AppError> {
    Ok(web::Json(
        service::count(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/v1/pickup-requests",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    request_body = CreatePickupRequest,
    responses(
        (status = 201, description = "Pickup request submitted", body = PickupEnvelope),
        (status = 400, description = "Validation error or H-1 violation", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Resident only / incomplete profile", body = ErrorEnvelope),
        (status = 404, description = "Resident account missing", body = ErrorEnvelope),
        (status = 422, description = "Daily quota exceeded", body = ErrorEnvelope)
    )
)]
pub async fn create_pickup_request(
    state: web::Data<AppState>,
    active: ActiveUser,
    payload: web::Json<CreatePickupRequest>,
) -> Result<HttpResponse, AppError> {
    let pickup = service::submit(&state, &active, payload.into_inner()).await?;
    Ok(HttpResponse::Created().json(PickupEnvelope { data: pickup }))
}

#[utoipa::path(
    post,
    path = "/v1/pickup-requests/{id}/approve",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Pickup request id")),
    responses(
        (status = 200, description = "Request scheduled", body = PickupEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only / other Area", body = ErrorEnvelope),
        (status = 404, description = "Pickup not found", body = ErrorEnvelope),
        (status = 409, description = "Invalid status transition", body = ErrorEnvelope)
    )
)]
pub async fn approve_pickup_request(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<web::Json<PickupEnvelope>, AppError> {
    let pickup = service::approve(&state, &active, id.into_inner()).await?;
    Ok(web::Json(PickupEnvelope { data: pickup }))
}

#[utoipa::path(
    post,
    path = "/v1/pickup-requests/{id}/reject",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Pickup request id")),
    request_body = RejectPickupRequest,
    responses(
        (status = 200, description = "Request rejected", body = PickupEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only / other Area", body = ErrorEnvelope),
        (status = 404, description = "Pickup not found", body = ErrorEnvelope),
        (status = 409, description = "Invalid status transition", body = ErrorEnvelope)
    )
)]
pub async fn reject_pickup_request(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
    payload: web::Json<RejectPickupRequest>,
) -> Result<web::Json<PickupEnvelope>, AppError> {
    let pickup = service::reject(&state, &active, id.into_inner(), payload.into_inner()).await?;
    Ok(web::Json(PickupEnvelope { data: pickup }))
}

#[utoipa::path(
    post,
    path = "/v1/pickup-requests/{id}/complete",
    tag = "pickup-requests",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Pickup request id")),
    responses(
        (status = 200, description = "Request completed (no QR)", body = PickupEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Collector only / other Area", body = ErrorEnvelope),
        (status = 404, description = "Pickup not found", body = ErrorEnvelope),
        (status = 409, description = "Invalid status transition", body = ErrorEnvelope)
    )
)]
pub async fn complete_pickup_request(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<web::Json<PickupEnvelope>, AppError> {
    let pickup = service::complete(&state, &active, id.into_inner()).await?;
    Ok(web::Json(PickupEnvelope { data: pickup }))
}
