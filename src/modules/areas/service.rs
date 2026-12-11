use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::modules::identity::extractor::ActiveUser;
use crate::modules::identity::service as identity_service;
use crate::shared::error::AppError;
use crate::shared::qr::{QrError, QrPayload, QrType};
use crate::shared::response::PageMeta;
use crate::shared::validation::validation_error;
use crate::state::AppState;

use super::domain::{Area, AreaFields};
use super::dto::{
    AreaCreatedResponse, AreaListResponse, AreaResponse, AreaValidationResponse, CreateAreaRequest,
    ListAreasQuery, UpdateAreaRequest,
};
use super::repository;

pub async fn list(
    state: &AppState,
    active: &ActiveUser,
    query: ListAreasQuery,
) -> Result<AreaListResponse, AppError> {
    active.require_admin()?;
    query.validate()?;

    let pagination = query.pagination();
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let total = repository::count(&state.pool, search, query.active).await?;
    let areas = repository::list(
        &state.pool,
        search,
        query.active,
        pagination.limit(),
        pagination.offset(),
    )
    .await?;

    let per_page = u64::from(pagination.per_page);
    let total_pages = if total == 0 {
        0
    } else {
        (total as u64).div_ceil(per_page) as u32
    };

    Ok(AreaListResponse {
        data: areas.iter().map(AreaResponse::from).collect(),
        meta: PageMeta {
            page: pagination.page,
            per_page: pagination.per_page,
            total: total as u64,
            total_pages,
        },
    })
}

pub async fn get(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
) -> Result<AreaResponse, AppError> {
    active.require_admin()?;

    let area = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(AreaResponse::from(&area))
}

/// Read-only lookup for other modules; does not apply admin authorization.
pub async fn lookup(pool: &PgPool, id: Uuid) -> Result<Option<Area>, AppError> {
    repository::find_by_id(pool, id).await.map_err(Into::into)
}

pub async fn validate(
    state: &AppState,
    active: &ActiveUser,
    qr_code: &str,
) -> Result<AreaValidationResponse, AppError> {
    active.require_admin()?;

    let payload: QrPayload = qr_code
        .parse()
        .map_err(|error: QrError| AppError::Validation {
            message: "Kode QR tidak valid.".to_owned(),
            details: Some(serde_json::json!({ "qr_code": [error.to_string()] })),
        })?;

    if payload.kind != QrType::Area {
        return Ok(AreaValidationResponse {
            valid: false,
            qr_type: payload.kind.as_str().to_owned(),
            area: None,
            reason: Some("unsupported_qr_type".to_owned()),
            message: Some("QR bukan AreaID yang dikenali.".to_owned()),
        });
    }

    let Some(area) = repository::find_by_area_qr_id(&state.pool, payload.id).await? else {
        return Ok(AreaValidationResponse {
            valid: false,
            qr_type: QrType::Area.as_str().to_owned(),
            area: None,
            reason: Some("qr_not_found".to_owned()),
            message: Some("AreaID tidak ditemukan.".to_owned()),
        });
    };

    if !area.active {
        return Ok(AreaValidationResponse {
            valid: false,
            qr_type: QrType::Area.as_str().to_owned(),
            area: None,
            reason: Some("area_inactive".to_owned()),
            message: Some("Area tidak aktif.".to_owned()),
        });
    }

    Ok(AreaValidationResponse {
        valid: true,
        qr_type: QrType::Area.as_str().to_owned(),
        area: Some(AreaResponse::from(&area)),
        reason: None,
        message: None,
    })
}

pub async fn create(
    state: &AppState,
    active: &ActiveUser,
    request: CreateAreaRequest,
) -> Result<AreaCreatedResponse, AppError> {
    active.require_admin()?;
    request.validate()?;

    let fields = AreaFields {
        rt_no: normalize_required("rt_no", &request.rt_no, 10)?,
        rw_no: normalize_required("rw_no", &request.rw_no, 10)?,
        sub_district: normalize_required("sub_district", &request.sub_district, 100)?,
        district: normalize_required("district", &request.district, 100)?,
        city: normalize_required("city", &request.city, 100)?,
    };

    let actor = active.user_id().to_string();
    let mut tx = state.pool.begin().await?;

    let area = repository::insert(&mut tx, Uuid::new_v4(), &fields, &actor)
        .await
        .map_err(map_write_error)?;

    let staff = identity_service::provision_area_staff(&mut tx, area.id, active.user_id()).await?;

    tx.commit().await?;

    Ok(AreaCreatedResponse {
        area: AreaResponse::from(&area),
        leader_login_qr: format!("leader:{}", staff.leader_login_qr_id),
        collector_login_qr: format!("collector:{}", staff.collector_login_qr_id),
    })
}

pub async fn update(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
    request: UpdateAreaRequest,
) -> Result<AreaResponse, AppError> {
    active.require_admin()?;
    request.validate()?;

    let mut conn = state.pool.acquire().await?;

    let current = repository::find_by_id(&mut *conn, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if request.rt_no.is_none()
        && request.rw_no.is_none()
        && request.sub_district.is_none()
        && request.district.is_none()
        && request.city.is_none()
        && request.active.is_none()
    {
        return Ok(AreaResponse::from(&current));
    }

    let fields = AreaFields {
        rt_no: match request.rt_no {
            Some(value) => normalize_required("rt_no", &value, 10)?,
            None => current.rt_no.clone(),
        },
        rw_no: match request.rw_no {
            Some(value) => normalize_required("rw_no", &value, 10)?,
            None => current.rw_no.clone(),
        },
        sub_district: match request.sub_district {
            Some(value) => normalize_required("sub_district", &value, 100)?,
            None => current.sub_district.clone(),
        },
        district: match request.district {
            Some(value) => normalize_required("district", &value, 100)?,
            None => current.district.clone(),
        },
        city: match request.city {
            Some(value) => normalize_required("city", &value, 100)?,
            None => current.city.clone(),
        },
    };

    let updated = repository::update(
        &mut conn,
        id,
        Some(&fields),
        request.active,
        &active.user_id().to_string(),
    )
    .await
    .map_err(map_write_error)?
    .ok_or(AppError::NotFound)?;

    Ok(AreaResponse::from(&updated))
}

pub async fn delete(state: &AppState, active: &ActiveUser, id: Uuid) -> Result<(), AppError> {
    active.require_admin()?;

    let actor = active.user_id().to_string();
    let mut tx = state.pool.begin().await?;

    repository::find_by_id(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if repository::has_references(&mut tx, id).await? {
        return Err(AppError::Conflict {
            message: "Area masih memiliki data terkait. Nonaktifkan area melalui PATCH.".to_owned(),
        });
    }

    repository::soft_delete(&mut tx, id, &actor).await?;
    tx.commit().await?;

    Ok(())
}

pub async fn regenerate_qr(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
) -> Result<AreaResponse, AppError> {
    active.require_admin()?;

    let mut conn = state.pool.acquire().await?;
    let area =
        repository::regenerate_qr(&mut conn, id, Uuid::new_v4(), &active.user_id().to_string())
            .await?
            .ok_or(AppError::NotFound)?;

    Ok(AreaResponse::from(&area))
}

fn normalize_required(field: &str, value: &str, max: usize) -> Result<String, AppError> {
    let value = value.trim();

    if value.is_empty() {
        return Err(validation_error(
            field,
            format!("{} wajib diisi.", label(field)),
        ));
    }

    if value.chars().count() > max {
        return Err(validation_error(
            field,
            format!("{} maksimal {max} karakter.", label(field)),
        ));
    }

    Ok(value.to_owned())
}

fn label(field: &str) -> &'static str {
    match field {
        "rt_no" => "RT",
        "rw_no" => "RW",
        "sub_district" => "Kelurahan",
        "district" => "Kecamatan",
        "city" => "Kota",
        _ => "Field",
    }
}

fn map_write_error(error: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &error
        && database_error.is_unique_violation()
    {
        return AppError::Conflict {
            message: "Area dengan alamat RT/RW tersebut sudah ada.".to_owned(),
        };
    }

    AppError::Database(error)
}

#[cfg(test)]
mod tests {
    use super::normalize_required;

    #[test]
    fn required_fields_are_trimmed_and_bounded() {
        assert_eq!(
            normalize_required("rt_no", "  03 ", 10).expect("valid"),
            "03"
        );
    }

    #[test]
    fn empty_and_too_long_values_are_rejected() {
        assert!(normalize_required("rt_no", "   ", 10).is_err());
        assert!(normalize_required("city", "x".repeat(101).as_str(), 100).is_err());
    }
}
