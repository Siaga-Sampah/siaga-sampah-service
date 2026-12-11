use actix_web::web;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::ErrorEnvelope;
use crate::state::AppState;

use super::dto::{AnalyticsEnvelope, AnalyticsQuery};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/v1/analytics").route(web::get().to(get_analytics)));
}

#[utoipa::path(
    get,
    path = "/v1/analytics",
    tag = "analytics",
    security(("bearer_auth" = [])),
    params(
        ("period" = String, Query, description = "Period YYYY-MM (required)"),
        ("area_id" = Option<Uuid>, Query, description = "Required for leader/collector; optional drill-down for admin")
    ),
    responses(
        (status = 200, description = "Monthly analytics snapshot", body = AnalyticsEnvelope),
        (status = 400, description = "Missing/invalid period", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Resident role or other Area", body = ErrorEnvelope)
    )
)]
pub async fn get_analytics(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<AnalyticsQuery>,
) -> Result<web::Json<AnalyticsEnvelope>, crate::shared::error::AppError> {
    Ok(web::Json(
        service::snapshot(&state, &active, query.into_inner()).await?,
    ))
}
