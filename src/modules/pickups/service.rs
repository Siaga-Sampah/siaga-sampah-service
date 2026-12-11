use chrono::Days;
use uuid::Uuid;
use validator::Validate;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::AppError;
use crate::shared::response::PageMeta;
use crate::shared::role::Role;
use crate::shared::validation::validation_error;
use crate::state::AppState;

use super::domain::PickupStatus;
use super::dto::{
    CountPickupsQuery, CreatePickupRequest, ListPickupsQuery, MinePickupsQuery, PickupCountData,
    PickupCountEnvelope, PickupListResponse, PickupResponse, RejectPickupRequest,
    TodayPickupsQuery,
};
use super::repository;

pub const DAILY_LIMIT: i64 = 5;

pub async fn list(
    state: &AppState,
    active: &ActiveUser,
    query: ListPickupsQuery,
) -> Result<PickupListResponse, AppError> {
    match active.role() {
        Role::Admin => active.require_admin()?,
        Role::Leader => require_leader(active)?,
        _ => return Err(AppError::Forbidden),
    }
    query.validate()?;

    if active.role() == Role::Leader {
        let area_id = query
            .area_id
            .ok_or_else(|| validation_error("area_id", "Area wajib diisi."))?;
        active.require_area(area_id)?;
    }

    // Leader's Task screen defaults to today onward; Admin sees everything unless filtered.
    let from = if active.role() == Role::Leader {
        query.from.or(Some(state.clock.today_wib()))
    } else {
        query.from
    };

    if let (Some(from), Some(to)) = (from, query.to)
        && from > to
    {
        return Err(validation_error("from", "Rentang tanggal tidak valid."));
    }

    let pagination = query.pagination();
    let total = repository::count(&state.pool, query.area_id, query.status, from, query.to).await?;
    let pickups = repository::list(
        &state.pool,
        query.area_id,
        query.status,
        from,
        query.to,
        pagination.limit(),
        pagination.offset(),
    )
    .await?;

    Ok(PickupListResponse {
        data: pickups.iter().map(PickupResponse::from).collect(),
        meta: PageMeta::new(pagination.page, pagination.per_page, total as u64),
    })
}

pub async fn mine(
    state: &AppState,
    active: &ActiveUser,
    query: MinePickupsQuery,
) -> Result<PickupListResponse, AppError> {
    require_resident(active)?;
    query.validate()?;

    let pagination = query.pagination();
    let total = repository::count_mine(&state.pool, active.user_id()).await?;
    let pickups = repository::list_mine(
        &state.pool,
        active.user_id(),
        pagination.limit(),
        pagination.offset(),
    )
    .await?;

    Ok(PickupListResponse {
        data: pickups.iter().map(PickupResponse::from).collect(),
        meta: PageMeta::new(pagination.page, pagination.per_page, total as u64),
    })
}

pub async fn today(
    state: &AppState,
    active: &ActiveUser,
    query: TodayPickupsQuery,
) -> Result<PickupListResponse, AppError> {
    require_collector(active)?;
    query.validate()?;

    let area_id = match query.area_id {
        Some(area_id) => {
            active.require_area(area_id)?;
            area_id
        }
        None => active.area_id().ok_or(AppError::Forbidden)?,
    };

    let date = state.clock.today_wib();
    let pagination = query.pagination();
    let total = repository::count_today(&state.pool, area_id, date).await?;
    let pickups = repository::list_today(
        &state.pool,
        area_id,
        date,
        pagination.limit(),
        pagination.offset(),
    )
    .await?;

    Ok(PickupListResponse {
        data: pickups.iter().map(PickupResponse::from).collect(),
        meta: PageMeta::new(pagination.page, pagination.per_page, total as u64),
    })
}

pub async fn count(
    state: &AppState,
    active: &ActiveUser,
    query: CountPickupsQuery,
) -> Result<PickupCountEnvelope, AppError> {
    match active.role() {
        Role::Resident => require_resident(active)?,
        Role::Leader => require_leader(active)?,
        _ => return Err(AppError::Forbidden),
    }
    active.require_area(query.area_id)?;

    let count = repository::count_for_date(&state.pool, query.area_id, query.date).await?;

    Ok(PickupCountEnvelope {
        data: PickupCountData {
            date: query.date,
            count,
            limit: DAILY_LIMIT,
            remaining: (DAILY_LIMIT - count).max(0),
        },
    })
}

pub async fn submit(
    state: &AppState,
    active: &ActiveUser,
    request: CreatePickupRequest,
) -> Result<PickupResponse, AppError> {
    require_resident(active)?;
    request.validate()?;

    let resident = active
        .identity
        .resident_profile()
        .ok_or(AppError::Forbidden)?;
    let area_id = resident.area_id;
    let user_name = resident
        .name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .ok_or(AppError::Forbidden)?;
    let user_address = resident
        .address
        .clone()
        .filter(|address| !address.trim().is_empty())
        .ok_or(AppError::Forbidden)?;

    let event_type = request.event_type.trim();
    if event_type.is_empty() {
        return Err(validation_error("event_type", "Jenis acara wajib diisi."));
    }

    let minimum_date = state.clock.today_wib() + Days::new(1);
    if request.pickup_date < minimum_date {
        return Err(validation_error(
            "pickup_date",
            "Tanggal pengambilan minimal H-1.",
        ));
    }

    let notes = request
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|notes| !notes.is_empty());

    let actor = active.user_id().to_string();
    let mut tx = state.pool.begin().await?;

    // Serializes quota checks for the same (Area, date) pair.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(area_id.to_string())
        .bind(request.pickup_date.to_string())
        .execute(&mut *tx)
        .await?;

    let count = repository::count_for_date(&mut *tx, area_id, request.pickup_date).await?;
    if count >= DAILY_LIMIT {
        return Err(AppError::QuotaExceeded);
    }

    let pickup = repository::insert(
        &mut tx,
        area_id,
        active.user_id(),
        &user_name,
        &user_address,
        event_type,
        request.pickup_date,
        notes,
        &actor,
    )
    .await?;

    tx.commit().await?;

    Ok(PickupResponse::from(&pickup))
}

pub async fn approve(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
) -> Result<PickupResponse, AppError> {
    require_leader(active)?;

    let pickup = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(pickup.area_id)?;

    if pickup.status != PickupStatus::Submitted {
        return Err(AppError::Conflict {
            message: "Pengajuan tidak dapat disetujui pada status ini.".to_owned(),
        });
    }

    let mut conn = state.pool.acquire().await?;
    let updated = repository::approve(&mut conn, id, active.user_id())
        .await?
        .ok_or_else(|| AppError::Conflict {
            message: "Pengajuan tidak dapat disetujui pada status ini.".to_owned(),
        })?;

    Ok(PickupResponse::from(&updated))
}

pub async fn reject(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
    request: RejectPickupRequest,
) -> Result<PickupResponse, AppError> {
    require_leader(active)?;

    let pickup = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(pickup.area_id)?;

    if pickup.status != PickupStatus::Submitted {
        return Err(AppError::Conflict {
            message: "Pengajuan tidak dapat ditolak pada status ini.".to_owned(),
        });
    }

    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty());

    let mut conn = state.pool.acquire().await?;
    let updated = repository::reject(&mut conn, id, active.user_id(), reason)
        .await?
        .ok_or_else(|| AppError::Conflict {
            message: "Pengajuan tidak dapat ditolak pada status ini.".to_owned(),
        })?;

    Ok(PickupResponse::from(&updated))
}

pub async fn complete(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
) -> Result<PickupResponse, AppError> {
    require_collector(active)?;

    let pickup = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(pickup.area_id)?;

    if pickup.status != PickupStatus::Scheduled {
        return Err(AppError::Conflict {
            message: "Pengajuan tidak dapat diselesaikan pada status ini.".to_owned(),
        });
    }

    let mut conn = state.pool.acquire().await?;
    let updated = repository::complete(&mut conn, id, active.user_id())
        .await?
        .ok_or_else(|| AppError::Conflict {
            message: "Pengajuan tidak dapat diselesaikan pada status ini.".to_owned(),
        })?;

    Ok(PickupResponse::from(&updated))
}

fn require_leader(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Leader)?;
    active.require_profile_complete()
}

fn require_collector(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Collector)?;
    active.require_profile_complete()
}

fn require_resident(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Resident)?;
    active.require_profile_complete()
}
