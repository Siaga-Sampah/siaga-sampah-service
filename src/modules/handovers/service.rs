use uuid::Uuid;
use validator::Validate;

use crate::modules::areas::service as areas_service;
use crate::modules::identity::extractor::ActiveUser;
use crate::modules::identity::service as identity_service;
use crate::shared::error::AppError;
use crate::shared::response::PageMeta;
use crate::shared::role::Role;
use crate::state::AppState;

use super::domain::HandoverStatus;
use super::dto::{
    CreateHandoverRequest, HandoverListResponse, HandoverResponse, ListHandoversQuery,
    PendingHandoverEnvelope, PendingHandoversQuery,
};
use super::repository;

pub async fn list(
    state: &AppState,
    active: &ActiveUser,
    query: ListHandoversQuery,
) -> Result<HandoverListResponse, AppError> {
    active.require_one_of(&[Role::Admin, Role::Leader, Role::Collector])?;
    if !active.role().is_admin() {
        active.require_profile_complete()?;
        active.require_area(query.area_id)?;
    }
    query.validate()?;

    let total = repository::count(&state.pool, query.area_id, query.status).await?;
    let handovers = repository::list(
        &state.pool,
        query.area_id,
        query.status,
        i64::from(query.per_page),
        i64::from(query.page.saturating_sub(1)) * i64::from(query.per_page),
    )
    .await?;

    Ok(HandoverListResponse {
        data: handovers
            .iter()
            .map(|handover| HandoverResponse::from_handover(handover, &state.media))
            .collect(),
        meta: PageMeta::new(query.page, query.per_page, total as u64),
    })
}

pub async fn pending(
    state: &AppState,
    active: &ActiveUser,
    query: PendingHandoversQuery,
) -> Result<PendingHandoverEnvelope, AppError> {
    require_collector(active)?;
    active.require_area(query.area_id)?;

    let handover = repository::find_pending(&state.pool, query.area_id).await?;

    Ok(PendingHandoverEnvelope {
        data: handover
            .as_ref()
            .map(|handover| HandoverResponse::from_handover(handover, &state.media)),
    })
}

pub async fn submit(
    state: &AppState,
    active: &ActiveUser,
    request: CreateHandoverRequest,
) -> Result<HandoverResponse, AppError> {
    require_leader(active)?;

    let area = areas_service::lookup(&state.pool, request.area_id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(area.id)?;

    if request.amount <= 0 {
        return Err(crate::shared::validation::validation_error(
            "amount",
            "Nominal harus lebih dari 0.",
        ));
    }
    let proof_photo_key = state
        .media
        .storage_key("proof_photo_key", &request.proof_photo_key)?;

    let recipient = identity_service::find_by_id(&state.pool, request.recipient_id).await?;
    let valid_recipient = recipient.as_ref().is_some_and(|identity| {
        identity.user.role == Role::Collector
            && identity.area_id() == Some(area.id)
            && identity.user.active
    });
    if !valid_recipient {
        return Err(AppError::NotFound);
    }

    let actor = active.user_id().to_string();
    let mut conn = state.pool.acquire().await?;
    let handover = repository::insert(
        &mut conn,
        area.id,
        active.user_id(),
        request.recipient_id,
        request.amount,
        &proof_photo_key,
        &actor,
    )
    .await?;

    Ok(HandoverResponse::from_handover(&handover, &state.media))
}

pub async fn confirm(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
) -> Result<HandoverResponse, AppError> {
    require_collector(active)?;

    let handover = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(handover.area_id)?;

    if handover.status != HandoverStatus::WaitingConfirmation {
        return Err(already_confirmed());
    }

    let actor = active.user_id().to_string();
    let mut conn = state.pool.acquire().await?;
    let updated = repository::confirm(&mut conn, id, &actor)
        .await?
        .ok_or_else(already_confirmed)?;

    Ok(HandoverResponse::from_handover(&updated, &state.media))
}

fn already_confirmed() -> AppError {
    AppError::Conflict {
        message: "Setoran sudah dikonfirmasi.".to_owned(),
    }
}

fn require_leader(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Leader)?;
    active.require_profile_complete()
}

fn require_collector(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Collector)?;
    active.require_profile_complete()
}
