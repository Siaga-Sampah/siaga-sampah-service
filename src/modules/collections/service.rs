use uuid::Uuid;
use validator::Validate;

use crate::modules::areas::service as areas_service;
use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::AppError;
use crate::shared::qr::{QrPayload, QrType};
use crate::shared::response::PageMeta;
use crate::shared::role::Role;
use crate::shared::validation::validation_error;
use crate::state::AppState;

use super::domain::CollectionStatus;
use super::dto::{
    ActiveCollectionScanEnvelope, CollectionScanListResponse, CollectionScanResponse,
    CompleteCollectionScanRequest, ListCollectionScansQuery, StartCollectionScanRequest,
};
use super::repository;

pub async fn list(
    state: &AppState,
    active: &ActiveUser,
    query: ListCollectionScansQuery,
) -> Result<CollectionScanListResponse, AppError> {
    active.require_one_of(&[Role::Admin, Role::Leader, Role::Collector])?;
    if !active.role().is_admin() {
        active.require_profile_complete()?;
        active.require_area(query.area_id)?;
    }
    query.validate()?;

    let pagination = query.pagination();
    let total = repository::count(&state.pool, query.area_id, query.date, query.status).await?;
    let scans = repository::list(
        &state.pool,
        query.area_id,
        query.date,
        query.status,
        pagination.limit(),
        pagination.offset(),
    )
    .await?;

    Ok(CollectionScanListResponse {
        data: scans
            .iter()
            .map(|scan| CollectionScanResponse::from_scan(scan, &state.media))
            .collect(),
        meta: PageMeta::new(pagination.page, pagination.per_page, total as u64),
    })
}

pub async fn active(
    state: &AppState,
    active: &ActiveUser,
    query: super::dto::ActiveCollectionScanQuery,
) -> Result<ActiveCollectionScanEnvelope, AppError> {
    require_collector(active)?;
    let area_id = resolve_area(active, query.area_id)?;

    let scan = repository::find_active(&state.pool, active.user_id(), area_id).await?;

    Ok(ActiveCollectionScanEnvelope {
        data: scan
            .as_ref()
            .map(|scan| CollectionScanResponse::from_scan(scan, &state.media)),
    })
}

pub async fn start(
    state: &AppState,
    active: &ActiveUser,
    request: StartCollectionScanRequest,
) -> Result<CollectionScanResponse, AppError> {
    require_collector(active)?;

    let area = areas_service::lookup(&state.pool, request.area_id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(area.id)?;
    validate_area_qr(request.area_qr_code.as_deref(), area.area_qr_id)?;

    let photo_key = state
        .media
        .storage_key("start_photo_key", &request.start_photo_key)?;
    let actor = active.user_id().to_string();
    let mut conn = state.pool.acquire().await?;

    let scan = repository::insert_start(&mut conn, area.id, active.user_id(), &photo_key, &actor)
        .await
        .map_err(map_scan_write_error)?;

    Ok(CollectionScanResponse::from_scan(&scan, &state.media))
}

pub async fn complete(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
    request: CompleteCollectionScanRequest,
) -> Result<CollectionScanResponse, AppError> {
    require_collector(active)?;

    let scan = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;

    let own_area = active.area_id().ok_or(AppError::Forbidden)?;
    if scan.user_id != active.user_id() || scan.area_id != own_area {
        return Err(AppError::Forbidden);
    }

    if scan.status != CollectionStatus::InProgress {
        return Err(AppError::Conflict {
            message: "Proses pengambilan sampah sudah selesai.".to_owned(),
        });
    }

    if request.area_qr_code.is_some() {
        let area = areas_service::lookup(&state.pool, scan.area_id)
            .await?
            .ok_or(AppError::NotFound)?;
        validate_area_qr(request.area_qr_code.as_deref(), area.area_qr_id)?;
    }
    let photo_key = state
        .media
        .storage_key("completion_photo_key", &request.completion_photo_key)?;

    if let Some(volume) = request.volume_liters
        && volume <= 0
    {
        return Err(validation_error(
            "volume_liters",
            "Volume harus lebih dari 0.",
        ));
    }

    let volume_liters = request
        .volume_liters
        .unwrap_or_else(|| request.estimated_volume.default_liters());
    let actor = active.user_id().to_string();
    let mut conn = state.pool.acquire().await?;

    let updated = repository::complete(
        &mut conn,
        id,
        &photo_key,
        request.estimated_volume,
        volume_liters,
        request.dominant_category,
        &actor,
    )
    .await?
    .ok_or_else(|| AppError::Conflict {
        message: "Proses pengambilan sampah sudah selesai.".to_owned(),
    })?;

    Ok(CollectionScanResponse::from_scan(&updated, &state.media))
}

fn require_collector(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Collector)?;
    active.require_profile_complete()
}

fn resolve_area(active: &ActiveUser, area_id: Option<Uuid>) -> Result<Uuid, AppError> {
    match area_id {
        Some(area_id) => {
            active.require_area(area_id)?;
            Ok(area_id)
        }
        None => active.area_id().ok_or(AppError::Forbidden),
    }
}

fn validate_area_qr(qr_code: Option<&str>, expected_area_qr_id: Uuid) -> Result<(), AppError> {
    let Some(qr_code) = qr_code else {
        return Ok(());
    };

    let payload: QrPayload = qr_code
        .parse()
        .map_err(|_| validation_error("area_qr_code", "Format QR area tidak valid."))?;

    if payload.kind != QrType::Area || payload.id != expected_area_qr_id {
        return Err(validation_error(
            "area_qr_code",
            "Kode QR area tidak sesuai.",
        ));
    }

    Ok(())
}

fn map_scan_write_error(error: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &error
        && database_error.is_unique_violation()
    {
        return AppError::Conflict {
            message: "Masih ada proses pengambilan sampah yang belum selesai.".to_owned(),
        };
    }

    AppError::Database(error)
}
