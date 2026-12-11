use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::modules::identity::extractor::ActiveUser;
use crate::modules::payments::domain::PaymentStatus;
use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::dto::{
    ByTokenQuery, ListPaymentsQuery, MinePaymentsQuery, PaymentEnvelope, PaymentListResponse,
    PendingPaymentsQuery, ReceiptEnvelope, RejectPaymentRequest, SubmitPaymentRequest,
};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/dues-payments")
            .service(web::resource("/mine").route(web::get().to(mine_payments)))
            .service(web::resource("/pending").route(web::get().to(pending_payments)))
            .service(web::resource("/by-token").route(web::get().to(by_token_payment)))
            .service(
                web::resource("")
                    .route(web::get().to(list_payments))
                    .route(web::post().to(submit_payment)),
            )
            .service(web::resource("/{id}/confirm").route(web::post().to(confirm_payment)))
            .service(web::resource("/{id}/reject").route(web::post().to(reject_payment)))
            .service(web::resource("/{id}/receipt").route(web::get().to(payment_receipt))),
    );
}

#[utoipa::path(
    get,
    path = "/v1/dues-payments",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Option<Uuid>, Query, description = "Required for leader; must match own Area"),
        ("period" = Option<String>, Query, description = "Period YYYY-MM"),
        ("status" = Option<PaymentStatus>, Query, description = "unpaid/pending/paid/rejected"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Payments sorted by user name", body = PaymentListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Admin/Leader only or other Area", body = ErrorEnvelope)
    )
)]
pub async fn list_payments(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ListPaymentsQuery>,
) -> Result<web::Json<PaymentListResponse>, AppError> {
    Ok(web::Json(
        service::list(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/dues-payments/mine",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    params(
        ("year" = Option<i16>, Query, description = "Filter by year"),
        ("period" = Option<String>, Query, description = "Filter by period YYYY-MM"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Caller's payments, newest period first", body = PaymentListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Resident only / incomplete profile", body = ErrorEnvelope)
    )
)]
pub async fn mine_payments(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<MinePaymentsQuery>,
) -> Result<web::Json<PaymentListResponse>, AppError> {
    Ok(web::Json(
        service::mine(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/dues-payments/pending",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    params(
        ("area_id" = Uuid, Query, description = "Must match the Leader's Area"),
        ("page" = Option<u32>, Query, description = "Page, default 1"),
        ("per_page" = Option<u32>, Query, description = "Page size, default 20, max 100")
    ),
    responses(
        (status = 200, description = "Awaiting Leader confirmation", body = PaymentListResponse),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only or other Area", body = ErrorEnvelope)
    )
)]
pub async fn pending_payments(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<PendingPaymentsQuery>,
) -> Result<web::Json<PaymentListResponse>, AppError> {
    Ok(web::Json(
        service::pending(&state, &active, query.into_inner()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/v1/dues-payments/by-token",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    params(("token" = String, Query, description = "Raw token TUN-YYMM-NNN from the Resident QR")),
    responses(
        (status = 200, description = "Pending payment details", body = PaymentEnvelope),
        (status = 400, description = "Missing token", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only", body = ErrorEnvelope),
        (status = 404, description = "Token unknown or outside the Leader's Area", body = ErrorEnvelope),
        (status = 409, description = "Payment is not pending", body = ErrorEnvelope)
    )
)]
pub async fn by_token_payment(
    state: web::Data<AppState>,
    active: ActiveUser,
    query: web::Query<ByTokenQuery>,
) -> Result<web::Json<PaymentEnvelope>, AppError> {
    let payment = service::by_token(&state, &active, query.into_inner()).await?;
    Ok(web::Json(PaymentEnvelope { data: payment }))
}

#[utoipa::path(
    post,
    path = "/v1/dues-payments",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    request_body = SubmitPaymentRequest,
    responses(
        (status = 201, description = "New payment row", body = PaymentEnvelope),
        (status = 200, description = "Reused unpaid/rejected row", body = PaymentEnvelope),
        (status = 400, description = "Validation error", body = ErrorEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Resident only / incomplete profile", body = ErrorEnvelope),
        (status = 404, description = "Resident account missing", body = ErrorEnvelope),
        (status = 409, description = "Period already pending or paid", body = ErrorEnvelope)
    )
)]
pub async fn submit_payment(
    state: web::Data<AppState>,
    active: ActiveUser,
    payload: web::Json<SubmitPaymentRequest>,
) -> Result<HttpResponse, AppError> {
    let (created, payment) = service::submit(&state, &active, payload.into_inner()).await?;
    let body = PaymentEnvelope { data: payment };

    if created {
        Ok(HttpResponse::Created().json(body))
    } else {
        Ok(HttpResponse::Ok().json(body))
    }
}

#[utoipa::path(
    post,
    path = "/v1/dues-payments/{id}/confirm",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Dues payment id")),
    responses(
        (status = 200, description = "Payment marked paid", body = PaymentEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only or other Area", body = ErrorEnvelope),
        (status = 404, description = "Payment unknown", body = ErrorEnvelope),
        (status = 409, description = "Payment is not pending", body = ErrorEnvelope)
    )
)]
pub async fn confirm_payment(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<web::Json<PaymentEnvelope>, AppError> {
    let payment = service::confirm(&state, &active, id.into_inner()).await?;
    Ok(web::Json(PaymentEnvelope { data: payment }))
}

#[utoipa::path(
    post,
    path = "/v1/dues-payments/{id}/reject",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Dues payment id")),
    request_body = RejectPaymentRequest,
    responses(
        (status = 200, description = "Payment rejected", body = PaymentEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Leader only or other Area", body = ErrorEnvelope),
        (status = 404, description = "Payment unknown", body = ErrorEnvelope),
        (status = 409, description = "Payment is not pending", body = ErrorEnvelope)
    )
)]
pub async fn reject_payment(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
    payload: web::Json<RejectPaymentRequest>,
) -> Result<web::Json<PaymentEnvelope>, AppError> {
    let payment = service::reject(&state, &active, id.into_inner(), payload.into_inner()).await?;
    Ok(web::Json(PaymentEnvelope { data: payment }))
}

#[utoipa::path(
    get,
    path = "/v1/dues-payments/{id}/receipt",
    tag = "dues-payments",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Dues payment id")),
    responses(
        (status = 200, description = "Receipt data", body = ReceiptEnvelope),
        (status = 401, description = "Missing or invalid token", body = ErrorEnvelope),
        (status = 403, description = "Not the owning Resident or Area Leader", body = ErrorEnvelope),
        (status = 404, description = "Payment unknown", body = ErrorEnvelope),
        (status = 409, description = "Payment not paid", body = ErrorEnvelope)
    )
)]
pub async fn payment_receipt(
    state: web::Data<AppState>,
    active: ActiveUser,
    id: web::Path<Uuid>,
) -> Result<web::Json<ReceiptEnvelope>, AppError> {
    Ok(web::Json(
        service::receipt(&state, &active, id.into_inner()).await?,
    ))
}
