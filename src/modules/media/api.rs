use actix_multipart::Multipart;
use actix_web::{HttpResponse, web};

use crate::shared::error::{AppError, ErrorEnvelope};
use crate::state::AppState;

use super::dto::{MediaEnvelope, MediaUploadRequest};
use super::service;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/v1/medias").route(web::post().to(upload_media)))
        .service(web::resource("/v1/medias/{key:.*}").route(web::get().to(download_media)));
}

#[utoipa::path(
    post,
    path = "/v1/medias",
    tag = "medias",
    request_body(content = MediaUploadRequest, content_type = "multipart/form-data"),
    responses(
        (status = 201, description = "File stored; full URL returned", body = MediaEnvelope),
        (status = 400, description = "Missing file, wrong type, or larger than 2 MB", body = ErrorEnvelope),
        (status = 500, description = "Storage unavailable", body = ErrorEnvelope)
    )
)]
pub async fn upload_media(
    state: web::Data<AppState>,
    payload: Multipart,
) -> Result<HttpResponse, AppError> {
    let media = service::upload(&state, payload).await?;
    Ok(HttpResponse::Created().json(MediaEnvelope { data: media }))
}

#[utoipa::path(
    get,
    path = "/v1/medias/{key}",
    tag = "medias",
    params(("key" = String, Path, description = "Object key, e.g. media/<uuid>.jpg")),
    responses(
        (status = 200, description = "File bytes"),
        (status = 400, description = "Invalid key", body = ErrorEnvelope),
        (status = 404, description = "Media not found", body = ErrorEnvelope),
        (status = 500, description = "Storage unavailable", body = ErrorEnvelope)
    )
)]
pub async fn download_media(
    state: web::Data<AppState>,
    key: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let (content_type, bytes) = service::download(&state, &key).await?;
    Ok(HttpResponse::Ok().content_type(content_type).body(bytes))
}
