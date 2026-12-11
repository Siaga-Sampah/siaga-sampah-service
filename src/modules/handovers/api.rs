use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::domain::HandoverStatus;
use super::dto::{
    CreateHandoverRequest, HandoverEnvelope, HandoverListResponse, ListHandoversQuery,
    PendingHandoverEnvelope, PendingHandoversQuery,
};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/cash-handovers")
            .service(web::resource("/pending").route(web::get().to(pending_handovers)))
            .service(
                web::resource("")
                    .route(web::get().to(list_handovers))
                    .route(web::post().to(submit_handover)),
            )
            .service(web::resource("/{id}/confirm").route(web::post().to(confirm_handover))),
    );
}

#[utoipa::path(
    get,
    path = "/v1/cash-handovers",
    tag = "cash-handovers",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Uuid, Query, description = "Area id (non-admin restricted to own Area)"),
        ("status" = Option<HandoverStatus>, Query, description = "waiting_confirmation/confirmed"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Handovers, newest submitted first", body = HandoverListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Role not allowed or other Area", body = ErrorEnvelope)
    )
)]
pub async fn list_handovers(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ListHandoversQuery>,
) -> Result<web::Json<HandoverListResponse>, AppError> {
    Ok(web::Json(
        service::list(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/cash-handovers/pending",
    tag = "cash-handovers",
    security(("bearer_auth" = [])),
    params(("area_id" = Uuid, Query, description = "Must match the Collector's Area")),
    responses(
        (status = 200, description = "Oldest waiting handover or null", body = PendingHandoverEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Collector only or other Area", body = ErrorEnvelope)
    )
)]
pub async fn pending_handovers(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<PendingHandoversQuery>,
) -> Result<web::Json<PendingHandoverEnvelope>, AppError> {
    Ok(web::Json(
        service::pending(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/v1/cash-handovers",
    tag = "cash-handovers",
    security(("bearer_auth" = [])),
    request_body = CreateHandoverRequest,
    responses(
        (status = 201, description = "Deposit submitted", body = HandoverEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only or other Area", body = ErrorEnvelope),
        (status = 404, description = "Area or recipient unknown", body = ErrorEnvelope)
    )
)]
pub async fn submit_handover(
    state: web::Data<AppState>,
    active: ActiveUser,
    payload: web::Json<CreateHandoverRequest>,
) -> Result<HttpResponse, AppError> {
    let handover = service::submit(&state, &active, payload.into_inner()).await?;
    Ok(HttpResponse::Created().json(HandoverEnvelope { data: handover }))
}

#[utoipa::path(
    post,
    path = "/v1/cash-handovers/{id}/confirm",
    tag = "cash-handovers",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Cash handover id")),
    responses(
        (status = 200, description = "Deposit confirmed", body = HandoverEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Collector only or other Area", body = ErrorEnvelope),
        (status = 404, description = "Handover unknown", body = ErrorEnvelope),
        (status = 409, description = "Already confirmed", body = ErrorEnvelope)
    )
)]
pub async fn confirm_handover(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<web::Json<HandoverEnvelope>, AppError> {
    let handover = service::confirm(&state, &active, id.into_inner()).await?;
    Ok(web::Json(HandoverEnvelope { data: handover }))
}
