use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::domain::{CashHandover, HandoverStatus};

const HANDOVER_COLUMNS: &str = "id, area_id, giver_id, recipient_id, amount, proof_photo_key, status, submitted_at, confirmed_at";

#[derive(Debug, FromRow)]
struct HandoverRow {
    id: Uuid,
    area_id: Uuid,
    giver_id: Uuid,
    recipient_id: Uuid,
    amount: i32,
    proof_photo_key: String,
    status: String,
    submitted_at: DateTime<Utc>,
    confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, thiserror::Error)]
#[error("invalid handover status stored in database: {0}")]
struct InvalidHandoverStatus(String);

impl TryFrom<HandoverRow> for CashHandover {
    type Error = InvalidHandoverStatus;

    fn try_from(row: HandoverRow) -> Result<Self, Self::Error> {
        let status = HandoverStatus::from_code(&row.status)
            .ok_or_else(|| InvalidHandoverStatus(row.status.clone()))?;

        Ok(Self {
            id: row.id,
            area_id: row.area_id,
            giver_id: row.giver_id,
            recipient_id: row.recipient_id,
            amount: row.amount,
            proof_photo_key: row.proof_photo_key,
            status,
            submitted_at: row.submitted_at,
            confirmed_at: row.confirmed_at,
        })
    }
}

fn decode_error(error: InvalidHandoverStatus) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

fn decode_row(row: Option<HandoverRow>) -> Result<Option<CashHandover>, sqlx::Error> {
    row.map(CashHandover::try_from)
        .transpose()
        .map_err(decode_error)
}

fn decode_rows(rows: Vec<HandoverRow>) -> Result<Vec<CashHandover>, sqlx::Error> {
    rows.into_iter()
        .map(CashHandover::try_from)
        .collect::<Result<Vec<_>, _>>()
        .map_err(decode_error)
}

pub async fn list(
    pool: &PgPool,
    area_id: Uuid,
    status: Option<HandoverStatus>,
    limit: i64,
    offset: i64,
) -> Result<Vec<CashHandover>, sqlx::Error> {
    let sql = format!(
        "SELECT {HANDOVER_COLUMNS} FROM cash_handovers
         WHERE deleted = false
           AND area_id = $1
           AND ($2::text IS NULL OR status = $2)
         ORDER BY submitted_at DESC
         LIMIT $3 OFFSET $4"
    );
    let rows = sqlx::query_as::<_, HandoverRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(status.map(HandoverStatus::as_str))
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count(
    pool: &PgPool,
    area_id: Uuid,
    status: Option<HandoverStatus>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM cash_handovers
         WHERE deleted = false
           AND area_id = $1
           AND ($2::text IS NULL OR status = $2)",
    )
    .bind(area_id)
    .bind(status.map(HandoverStatus::as_str))
    .fetch_one(pool)
    .await
}

pub async fn find_pending(
    pool: &PgPool,
    area_id: Uuid,
) -> Result<Option<CashHandover>, sqlx::Error> {
    let sql = format!(
        "SELECT {HANDOVER_COLUMNS} FROM cash_handovers
         WHERE deleted = false AND area_id = $1 AND status = 'waiting_confirmation'
         ORDER BY submitted_at ASC
         LIMIT 1"
    );
    let row = sqlx::query_as::<_, HandoverRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .fetch_optional(pool)
        .await?;

    decode_row(row)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<CashHandover>, sqlx::Error> {
    let sql =
        format!("SELECT {HANDOVER_COLUMNS} FROM cash_handovers WHERE id = $1 AND deleted = false");
    let row = sqlx::query_as::<_, HandoverRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;

    decode_row(row)
}

pub async fn insert(
    conn: &mut PgConnection,
    area_id: Uuid,
    giver_id: Uuid,
    recipient_id: Uuid,
    amount: i32,
    proof_photo_key: &str,
    actor: &str,
) -> Result<CashHandover, sqlx::Error> {
    let sql = format!(
        "INSERT INTO cash_handovers
            (area_id, giver_id, recipient_id, amount, proof_photo_key, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {HANDOVER_COLUMNS}"
    );
    let row = sqlx::query_as::<_, HandoverRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(giver_id)
        .bind(recipient_id)
        .bind(amount)
        .bind(proof_photo_key)
        .bind(actor)
        .fetch_one(conn)
        .await?;

    CashHandover::try_from(row).map_err(decode_error)
}

pub async fn confirm(
    conn: &mut PgConnection,
    id: Uuid,
    actor: &str,
) -> Result<Option<CashHandover>, sqlx::Error> {
    let sql = format!(
        "UPDATE cash_handovers
         SET status = 'confirmed', confirmed_at = now(),
             modified_by = $2, modified_at = now()
         WHERE id = $1 AND status = 'waiting_confirmation' AND deleted = false
         RETURNING {HANDOVER_COLUMNS}"
    );
    let row = sqlx::query_as::<_, HandoverRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor)
        .fetch_optional(conn)
        .await?;

    decode_row(row)
}
