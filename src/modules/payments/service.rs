use sqlx::PgConnection;
use uuid::Uuid;
use validator::Validate;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::AppError;
use crate::shared::period::Period;
use crate::shared::response::PageMeta;
use crate::shared::role::Role;
use crate::shared::validation::validation_error;
use crate::state::AppState;

use super::domain::{PaymentMethod, PaymentStatus};
use super::dto::{
    ByTokenQuery, ListPaymentsQuery, MinePaymentsQuery, PaymentListResponse, PaymentResponse,
    PendingPaymentsQuery, ReceiptEnvelope, ReceiptResponse, RejectPaymentRequest,
    SubmitPaymentRequest,
};
use super::repository::{self, NewPayment};

const MONTHS: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

pub async fn list(
    state: &AppState,
    active: &ActiveUser,
    query: ListPaymentsQuery,
) -> Result<PaymentListResponse, AppError> {
    active.require_one_of(&[Role::Admin, Role::Leader])?;

    if !active.role().is_admin() {
        active.require_profile_complete()?;
        let area_id = query
            .area_id
            .ok_or_else(|| validation_error("area_id", "Area wajib diisi."))?;
        active.require_area(area_id)?;
    }
    query.validate()?;

    let period = query.period.as_deref().map(parse_period).transpose()?;
    let total = repository::count(&state.pool, query.area_id, period, query.status).await?;
    let payments = repository::list(
        &state.pool,
        query.area_id,
        period,
        query.status,
        i64::from(query.per_page),
        i64::from(query.page.saturating_sub(1)) * i64::from(query.per_page),
    )
    .await?;

    Ok(PaymentListResponse {
        data: payments.iter().map(PaymentResponse::from).collect(),
        meta: PageMeta::new(query.page, query.per_page, total as u64),
    })
}

pub async fn mine(
    state: &AppState,
    active: &ActiveUser,
    query: MinePaymentsQuery,
) -> Result<PaymentListResponse, AppError> {
    require_resident(active)?;
    query.validate()?;

    let period = query.period.as_deref().map(parse_period).transpose()?;
    let year = period.map(|period| period.year).or(query.year);
    let month = period.map(|period| period.month);

    let total = repository::count_mine(&state.pool, active.user_id(), year, month).await?;
    let payments = repository::list_mine(
        &state.pool,
        active.user_id(),
        year,
        month,
        i64::from(query.per_page),
        i64::from(query.page.saturating_sub(1)) * i64::from(query.per_page),
    )
    .await?;

    Ok(PaymentListResponse {
        data: payments.iter().map(PaymentResponse::from).collect(),
        meta: PageMeta::new(query.page, query.per_page, total as u64),
    })
}

pub async fn pending(
    state: &AppState,
    active: &ActiveUser,
    query: PendingPaymentsQuery,
) -> Result<PaymentListResponse, AppError> {
    require_leader(active)?;
    active.require_area(query.area_id)?;
    query.validate()?;

    let total = repository::count_pending(&state.pool, query.area_id).await?;
    let payments = repository::list_pending(
        &state.pool,
        query.area_id,
        i64::from(query.per_page),
        i64::from(query.page.saturating_sub(1)) * i64::from(query.per_page),
    )
    .await?;

    Ok(PaymentListResponse {
        data: payments.iter().map(PaymentResponse::from).collect(),
        meta: PageMeta::new(query.page, query.per_page, total as u64),
    })
}

pub async fn by_token(
    state: &AppState,
    active: &ActiveUser,
    query: ByTokenQuery,
) -> Result<PaymentResponse, AppError> {
    require_leader(active)?;

    let token = query.token.trim();
    if token.is_empty() {
        return Err(validation_error("token", "Token wajib diisi."));
    }

    // Another Area's token is reported as not found on purpose.
    let payment = repository::find_by_token(&state.pool, token)
        .await?
        .filter(|payment| active.area_id() == Some(payment.area_id))
        .ok_or(AppError::NotFound)?;

    if payment.status != PaymentStatus::Pending {
        return Err(AppError::Conflict {
            message: "Pembayaran tidak menunggu konfirmasi.".to_owned(),
        });
    }

    Ok(PaymentResponse::from(&payment))
}

/// Returns `(created, payment)`: `true` for a new row, `false` for a reused row.
pub async fn submit(
    state: &AppState,
    active: &ActiveUser,
    request: SubmitPaymentRequest,
) -> Result<(bool, PaymentResponse), AppError> {
    require_resident(active)?;

    let period = parse_period(&request.period)?;
    if request.amount <= 0 {
        return Err(validation_error("amount", "Nominal harus lebih dari 0."));
    }
    if let Some(method) = request.method
        && method != PaymentMethod::Cash
    {
        return Err(validation_error(
            "method",
            "Metode pembayaran selain tunai belum aktif.",
        ));
    }

    let resident = active
        .identity
        .resident_profile()
        .ok_or(AppError::Forbidden)?;
    let actor = active.user_id().to_string();
    let mut tx = state.pool.begin().await?;

    // Serializes token generation per period.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind("dues-token")
        .bind(period.to_string())
        .execute(&mut *tx)
        .await?;

    let existing = repository::find_by_user_period(&mut *tx, active.user_id(), period).await?;

    if let Some(payment) = &existing
        && payment.status.blocks_resubmit()
    {
        return Err(AppError::Conflict {
            message: "Pembayaran periode ini sudah diajukan.".to_owned(),
        });
    }

    let token = next_token(&mut tx, period).await?;

    let (created, payment) = if let Some(payment) = existing {
        let updated = repository::resubmit(&mut tx, payment.id, request.amount, &token, &actor)
            .await?
            .ok_or_else(|| AppError::Conflict {
                message: "Pembayaran periode ini sudah diajukan.".to_owned(),
            })?;
        (false, updated)
    } else {
        let created = repository::insert(
            &mut tx,
            &NewPayment {
                area_id: resident.area_id,
                user_id: active.user_id(),
                user_name: resident.name.as_deref().unwrap_or_default(),
                user_address: resident.address.as_deref().unwrap_or_default(),
                period,
                amount: request.amount,
                token: &token,
                actor: &actor,
            },
        )
        .await?;
        (true, created)
    };

    tx.commit().await?;

    Ok((created, PaymentResponse::from(&payment)))
}

pub async fn confirm(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
) -> Result<PaymentResponse, AppError> {
    require_leader(active)?;

    let payment = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(payment.area_id)?;

    if payment.status != PaymentStatus::Pending {
        return Err(conflict_status());
    }

    let mut conn = state.pool.acquire().await?;
    let updated = repository::confirm(&mut conn, id, active.user_id())
        .await?
        .ok_or_else(conflict_status)?;

    Ok(PaymentResponse::from(&updated))
}

pub async fn reject(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
    request: RejectPaymentRequest,
) -> Result<PaymentResponse, AppError> {
    require_leader(active)?;

    let payment = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    active.require_area(payment.area_id)?;

    if payment.status != PaymentStatus::Pending {
        return Err(conflict_status());
    }

    let reason = request
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty());

    let mut conn = state.pool.acquire().await?;
    let updated = repository::reject(&mut conn, id, active.user_id(), reason)
        .await?
        .ok_or_else(conflict_status)?;

    Ok(PaymentResponse::from(&updated))
}

pub async fn receipt(
    state: &AppState,
    active: &ActiveUser,
    id: Uuid,
) -> Result<ReceiptEnvelope, AppError> {
    active.require_one_of(&[Role::Resident, Role::Leader])?;
    active.require_profile_complete()?;

    let payment = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;

    match active.role() {
        Role::Resident if payment.user_id != active.user_id() => return Err(AppError::Forbidden),
        Role::Leader => active.require_area(payment.area_id)?,
        Role::Resident => {}
        _ => return Err(AppError::Forbidden),
    }

    if payment.status != PaymentStatus::Paid {
        return Err(AppError::Conflict {
            message: "Pembayaran belum lunas.".to_owned(),
        });
    }

    let paid_at = payment.paid_at.ok_or_else(|| {
        AppError::Unexpected(anyhow::anyhow!(
            "paid dues payment {id} has no paid_at timestamp"
        ))
    })?;

    Ok(ReceiptEnvelope {
        data: ReceiptResponse {
            transaction_id: payment.id,
            user_name: payment.user_name,
            period_label: period_label(payment.period),
            amount: payment.amount,
            method: payment.method,
            paid_at: crate::shared::clock::to_wib(paid_at),
        },
    })
}

async fn next_token(conn: &mut PgConnection, period: Period) -> Result<String, AppError> {
    let max = repository::max_token_sequence(&mut *conn, period).await?;
    let sequence = max + 1;

    Ok(format!(
        "TUN-{:02}{:02}-{:03}",
        period.year % 100,
        period.month,
        sequence
    ))
}

fn parse_period(value: &str) -> Result<Period, AppError> {
    value.parse().map_err(|_| {
        validation_error(
            "period",
            "Periode harus menggunakan format YYYY-MM dengan bulan 01-12.",
        )
    })
}

fn period_label(period: Period) -> String {
    let month = MONTHS
        .get(usize::from(period.month.saturating_sub(1)))
        .copied()
        .unwrap_or("Bulan");
    format!("{month} {}", period.year)
}

fn conflict_status() -> AppError {
    AppError::Conflict {
        message: "Pembayaran tidak menunggu konfirmasi.".to_owned(),
    }
}

fn require_leader(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Leader)?;
    active.require_profile_complete()
}

fn require_resident(active: &ActiveUser) -> Result<(), AppError> {
    active.require_role(Role::Resident)?;
    active.require_profile_complete()
}

#[cfg(test)]
mod tests {
    use super::{parse_period, period_label};

    #[test]
    fn period_label_uses_indonesian_month_names() {
        let period = parse_period("2026-12").expect("period");
        assert_eq!(period_label(period), "Desember 2026");
    }

    #[test]
    fn invalid_period_is_a_validation_error() {
        assert!(parse_period("2026-13").is_err());
        assert!(parse_period("2026").is_err());
    }
}
