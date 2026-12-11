use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{Executor, FromRow, PgConnection, PgPool, Postgres};
use uuid::Uuid;

use super::domain::{Pickup, PickupStatus};

const PICKUP_COLUMNS: &str = "id, area_id, user_id, user_name, user_address, event_type, pickup_date, status, reviewed_by, reviewed_at, rejection_reason, completed_by, completed_at, notes, created_at";

#[derive(Debug, FromRow)]
struct PickupRow {
    id: Uuid,
    area_id: Uuid,
    user_id: Uuid,
    user_name: String,
    user_address: String,
    event_type: String,
    pickup_date: NaiveDate,
    status: String,
    reviewed_by: Option<Uuid>,
    reviewed_at: Option<DateTime<Utc>>,
    rejection_reason: Option<String>,
    completed_by: Option<Uuid>,
    completed_at: Option<DateTime<Utc>>,
    notes: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
#[error("invalid pickup status stored in database: {0}")]
struct InvalidPickupStatus(String);

impl TryFrom<PickupRow> for Pickup {
    type Error = InvalidPickupStatus;

    fn try_from(row: PickupRow) -> Result<Self, Self::Error> {
        let status = PickupStatus::from_code(&row.status)
            .ok_or_else(|| InvalidPickupStatus(row.status.clone()))?;

        Ok(Self {
            id: row.id,
            area_id: row.area_id,
            user_id: row.user_id,
            user_name: row.user_name,
            user_address: row.user_address,
            event_type: row.event_type,
            pickup_date: row.pickup_date,
            status,
            reviewed_by: row.reviewed_by,
            reviewed_at: row.reviewed_at,
            rejection_reason: row.rejection_reason,
            completed_by: row.completed_by,
            completed_at: row.completed_at,
            notes: row.notes,
            created_at: row.created_at,
        })
    }
}

fn decode_error(error: InvalidPickupStatus) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

fn decode_row(row: Option<PickupRow>) -> Result<Option<Pickup>, sqlx::Error> {
    row.map(Pickup::try_from).transpose().map_err(decode_error)
}

fn decode_rows(rows: Vec<PickupRow>) -> Result<Vec<Pickup>, sqlx::Error> {
    rows.into_iter()
        .map(Pickup::try_from)
        .collect::<Result<Vec<_>, _>>()
        .map_err(decode_error)
}

pub async fn list(
    pool: &PgPool,
    area_id: Option<Uuid>,
    status: Option<PickupStatus>,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Pickup>, sqlx::Error> {
    let sql = format!(
        "SELECT {PICKUP_COLUMNS} FROM pickup_requests
         WHERE deleted = false
           AND ($1::uuid IS NULL OR area_id = $1)
           AND ($2::text IS NULL OR status = $2)
           AND ($3::date IS NULL OR pickup_date >= $3)
           AND ($4::date IS NULL OR pickup_date <= $4)
         ORDER BY pickup_date ASC, created_at ASC
         LIMIT $5 OFFSET $6"
    );
    let rows = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(status.map(PickupStatus::as_str))
        .bind(from)
        .bind(to)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count(
    pool: &PgPool,
    area_id: Option<Uuid>,
    status: Option<PickupStatus>,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM pickup_requests
         WHERE deleted = false
           AND ($1::uuid IS NULL OR area_id = $1)
           AND ($2::text IS NULL OR status = $2)
           AND ($3::date IS NULL OR pickup_date >= $3)
           AND ($4::date IS NULL OR pickup_date <= $4)",
    )
    .bind(area_id)
    .bind(status.map(PickupStatus::as_str))
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

pub async fn list_mine(
    pool: &PgPool,
    user_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<Pickup>, sqlx::Error> {
    let sql = format!(
        "SELECT {PICKUP_COLUMNS} FROM pickup_requests
         WHERE deleted = false AND user_id = $1
         ORDER BY pickup_date DESC, created_at DESC
         LIMIT $2 OFFSET $3"
    );
    let rows = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count_mine(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM pickup_requests WHERE deleted = false AND user_id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn list_today(
    pool: &PgPool,
    area_id: Uuid,
    date: NaiveDate,
    limit: i64,
    offset: i64,
) -> Result<Vec<Pickup>, sqlx::Error> {
    let sql = format!(
        "SELECT {PICKUP_COLUMNS} FROM pickup_requests
         WHERE deleted = false
           AND area_id = $1
           AND pickup_date = $2
           AND status = 'scheduled'
         ORDER BY created_at ASC
         LIMIT $3 OFFSET $4"
    );
    let rows = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(date)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count_today(
    pool: &PgPool,
    area_id: Uuid,
    date: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM pickup_requests
         WHERE deleted = false AND area_id = $1 AND pickup_date = $2 AND status = 'scheduled'",
    )
    .bind(area_id)
    .bind(date)
    .fetch_one(pool)
    .await
}

pub async fn count_for_date<'e, E>(
    executor: E,
    area_id: Uuid,
    date: NaiveDate,
) -> Result<i64, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_scalar(
        "SELECT count(*) FROM pickup_requests
         WHERE deleted = false AND area_id = $1 AND pickup_date = $2",
    )
    .bind(area_id)
    .bind(date)
    .fetch_one(executor)
    .await
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Pickup>, sqlx::Error> {
    let sql =
        format!("SELECT {PICKUP_COLUMNS} FROM pickup_requests WHERE id = $1 AND deleted = false");
    let row = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;

    decode_row(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert(
    conn: &mut PgConnection,
    area_id: Uuid,
    user_id: Uuid,
    user_name: &str,
    user_address: &str,
    event_type: &str,
    pickup_date: NaiveDate,
    notes: Option<&str>,
    actor: &str,
) -> Result<Pickup, sqlx::Error> {
    let sql = format!(
        "INSERT INTO pickup_requests
            (area_id, user_id, user_name, user_address, event_type, pickup_date, notes, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {PICKUP_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(user_id)
        .bind(user_name)
        .bind(user_address)
        .bind(event_type)
        .bind(pickup_date)
        .bind(notes)
        .bind(actor)
        .fetch_one(conn)
        .await?;

    Pickup::try_from(row).map_err(decode_error)
}

pub async fn approve(
    conn: &mut PgConnection,
    id: Uuid,
    leader_id: Uuid,
) -> Result<Option<Pickup>, sqlx::Error> {
    let sql = format!(
        "UPDATE pickup_requests
         SET status = 'scheduled', reviewed_by = $2, reviewed_at = now(),
             modified_by = $2::text, modified_at = now()
         WHERE id = $1 AND status = 'submitted' AND deleted = false
         RETURNING {PICKUP_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(leader_id)
        .fetch_optional(conn)
        .await?;

    decode_row(row)
}

pub async fn reject(
    conn: &mut PgConnection,
    id: Uuid,
    leader_id: Uuid,
    reason: Option<&str>,
) -> Result<Option<Pickup>, sqlx::Error> {
    let sql = format!(
        "UPDATE pickup_requests
         SET status = 'rejected', reviewed_by = $2, reviewed_at = now(),
             rejection_reason = $3, modified_by = $2::text, modified_at = now()
         WHERE id = $1 AND status = 'submitted' AND deleted = false
         RETURNING {PICKUP_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(leader_id)
        .bind(reason)
        .fetch_optional(conn)
        .await?;

    decode_row(row)
}

pub async fn complete(
    conn: &mut PgConnection,
    id: Uuid,
    collector_id: Uuid,
) -> Result<Option<Pickup>, sqlx::Error> {
    let sql = format!(
        "UPDATE pickup_requests
         SET status = 'completed', completed_by = $2, completed_at = now(),
             modified_by = $2::text, modified_at = now()
         WHERE id = $1 AND status = 'scheduled' AND deleted = false
         RETURNING {PICKUP_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PickupRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(collector_id)
        .fetch_optional(conn)
        .await?;

    decode_row(row)
}
