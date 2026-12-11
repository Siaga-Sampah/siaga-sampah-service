use uuid::Uuid;
use validator::Validate;

use crate::modules::areas::service as areas_service;
use crate::modules::identity::domain::ProfileUpdate;
use crate::modules::identity::extractor::ActiveUser;
use crate::modules::identity::service as identity_service;
use crate::shared::error::AppError;
use crate::shared::response::PageMeta;
use crate::shared::role::Role;
use crate::state::AppState;

use super::dto::{
    CreateResidentRequest, ListResidentsQuery, ResidentListResponse, ResidentResponse,
    UpdateResidentRequest,
};
use super::repository;

pub async fn list(
    state: &AppState,
    active: &ActiveUser,
    query: ListResidentsQuery,
) -> Result<ResidentListResponse, AppError> {
    require_leader(active)?;
    active.require_area(query.area_id)?;
    query.validate()?;

    let pagination = query.pagination();
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let total = repository::count(&state.pool, query.area_id, search).await?;
    let residents = repository::list(
        &state.pool,
        query.area_id,
        search,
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

    Ok(ResidentListResponse {
        data: residents
            .iter()
            .map(|resident| ResidentResponse::from_resident(resident, &state.media))
            .collect(),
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
    user_id: Uuid,
) -> Result<ResidentResponse, AppError> {
    require_leader(active)?;

    let resident = repository::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(resident.area_id)?;

    Ok(ResidentResponse::from_resident(&resident, &state.media))
}

pub async fn create(
    state: &AppState,
    active: &ActiveUser,
    request: CreateResidentRequest,
) -> Result<ResidentResponse, AppError> {
    require_leader(active)?;

    let area = areas_service::lookup(&state.pool, request.area_id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(area.id)?;

    let actor = active.user_id().to_string();
    let mut tx = state.pool.begin().await?;

    let role_id = identity_service::find_role_id(&mut tx, "resident").await?;
    let resident = repository::create(&mut tx, role_id, area.id, Uuid::new_v4(), &actor).await?;

    tx.commit().await?;

    Ok(ResidentResponse::from_resident(&resident, &state.media))
}

pub async fn update(
    state: &AppState,
    active: &ActiveUser,
    user_id: Uuid,
    request: UpdateResidentRequest,
) -> Result<ResidentResponse, AppError> {
    require_leader(active)?;

    let resident = repository::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(resident.area_id)?;

    let identity = identity_service::find_by_id(&state.pool, user_id)
        .await?
        .ok_or(AppError::NotFound)?;

    let photo_key = request
        .photo_key
        .map(|value| {
            value
                .map(|url| state.media.storage_key("photo_key", &url))
                .transpose()
        })
        .transpose()?;

    identity_service::update_profile(
        &state.pool,
        &identity,
        ProfileUpdate {
            name: request.name,
            address: request.address,
            family_count: request.family_count,
            photo_key,
        },
        active.user_id(),
    )
    .await?;

    let updated = repository::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(ResidentResponse::from_resident(&updated, &state.media))
}

pub async fn delete(state: &AppState, active: &ActiveUser, user_id: Uuid) -> Result<(), AppError> {
    require_leader(active)?;

    let resident = repository::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(resident.area_id)?;

    let actor = active.user_id().to_string();
    let mut tx = state.pool.begin().await?;

    if repository::has_references(&mut tx, user_id).await? {
        return Err(AppError::Conflict {
            message: "Warga masih memiliki data terkait.".to_owned(),
        });
    }

    repository::soft_delete(&mut tx, user_id, &actor).await?;
    tx.commit().await?;

    Ok(())
}

fn require_leader(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Leader)?;
    active.require_profile_complete()
}
