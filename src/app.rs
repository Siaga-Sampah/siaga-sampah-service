use std::sync::Arc;

use actix_web::{App, HttpResponse, HttpServer, Responder, http::header, web};
use serde::Serialize;
use sqlx::PgPool;
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

use crate::config::Settings;
use crate::shared::openapi::ApiDoc;

pub const SERVICE_NAME: &str = "siaga-sampah-service";

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub settings: Arc<Settings>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthStatus {
    pub status: String,
    pub service: String,
}

impl HealthStatus {
    fn ok() -> Self {
        Self {
            status: "ok".to_owned(),
            service: SERVICE_NAME.to_owned(),
        }
    }

    fn unavailable() -> Self {
        Self {
            status: "unavailable".to_owned(),
            service: SERVICE_NAME.to_owned(),
        }
    }
}

#[utoipa::path(
    get,
    path = "/health/live",
    tag = "health",
    responses((status = 200, description = "Service is alive", body = HealthStatus))
)]
pub async fn health_live() -> impl Responder {
    web::Json(HealthStatus::ok())
}

#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = 200, description = "Service and database are ready", body = HealthStatus),
        (status = 503, description = "Database is not reachable", body = HealthStatus)
    )
)]
pub async fn health_ready(state: web::Data<AppState>) -> HttpResponse {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => HttpResponse::Ok().json(HealthStatus::ok()),
        Err(error) => {
            tracing::error!(%error, "database readiness check failed");
            HttpResponse::ServiceUnavailable().json(HealthStatus::unavailable())
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/health/live").route(web::get().to(health_live)))
        .service(web::resource("/health/ready").route(web::get().to(health_ready)));
}

pub async fn run(state: AppState) -> std::io::Result<()> {
    let bind_address = state.settings.bind_address();
    tracing::info!(%bind_address, "starting HTTP server");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .app_data(web::JsonConfig::default().limit(1_048_576))
            .wrap(tracing_actix_web::TracingLogger::default())
            .configure(configure)
            .service(web::resource("/docs").route(web::get().to(redirect_to_docs)))
            .service(
                SwaggerUi::new("/docs/{_:.*}").url("/api-docs/openapi.json", ApiDoc::openapi()),
            )
    })
    .bind(bind_address)?
    .run()
    .await
}

async fn redirect_to_docs() -> HttpResponse {
    HttpResponse::Found()
        .insert_header((header::LOCATION, "/docs/"))
        .finish()
}
