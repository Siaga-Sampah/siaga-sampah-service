use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::domain::{CollectionScan, CollectionStatus, EstimatedVolume, WasteCategory};

const SCAN_COLUMNS: &str = "id, area_id, user_id, started_at, start_photo_key, completed_at, completion_photo_key, estimated_volume, volume_liters, dominant_category, status";

#[derive(Debug, FromRow)]
struct ScanRow {
    id: Uuid,
    area_id: Uuid,
    user_id: Uuid,
    started_at: DateTime<Utc>,
    start_photo_key: String,
    completed_at: Option<DateTime<Utc>>,
    completion_photo_key: Option<String>,
    estimated_volume: Option<String>,
    volume_liters: Option<i32>,
    dominant_category: Option<String>,
    status: String,
}

#[derive(Debug, thiserror::Error)]
#[error("invalid collection scan value stored in database: {0}")]
struct InvalidScanValue(String);

impl TryFrom<ScanRow> for CollectionScan {
    type Error = InvalidScanValue;

    fn try_from(row: ScanRow) -> Result<Self, Self::Error> {
        let status = CollectionStatus::from_code(&row.status)
            .ok_or_else(|| InvalidScanValue(row.status.clone()))?;
        let estimated_volume = row
            .estimated_volume
            .as_deref()
            .map(|value| {
                EstimatedVolume::from_code(value).ok_or_else(|| InvalidScanValue(value.to_owned()))
            })
            .transpose()?;
        let dominant_category = row
            .dominant_category
            .as_deref()
            .map(|value| {
                WasteCategory::from_code(value).ok_or_else(|| InvalidScanValue(value.to_owned()))
            })
            .transpose()?;

        Ok(Self {
            id: row.id,
            area_id: row.area_id,
            user_id: row.user_id,
            started_at: row.started_at,
            start_photo_key: row.start_photo_key,
            completed_at: row.completed_at,
            completion_photo_key: row.completion_photo_key,
            estimated_volume,
            volume_liters: row.volume_liters,
            dominant_category,
            status,
        })
    }
}

fn decode_error(error: InvalidScanValue) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

fn decode_row(row: Option<ScanRow>) -> Result<Option<CollectionScan>, sqlx::Error> {
    row.map(CollectionScan::try_from)
        .transpose()
        .map_err(decode_error)
}

fn decode_rows(rows: Vec<ScanRow>) -> Result<Vec<CollectionScan>, sqlx::Error> {
    rows.into_iter()
        .map(CollectionScan::try_from)
        .collect::<Result<Vec<_>, _>>()
        .map_err(decode_error)
}

pub async fn list(
    pool: &PgPool,
    area_id: Uuid,
    date: Option<NaiveDate>,
    status: Option<CollectionStatus>,
    limit: i64,
    offset: i64,
) -> Result<Vec<CollectionScan>, sqlx::Error> {
    let sql = format!(
        "SELECT {SCAN_COLUMNS} FROM collection_scans
         WHERE deleted = false
           AND area_id = $1
           AND ($2::date IS NULL OR
                (COALESCE(completed_at, started_at) AT TIME ZONE 'Asia/Jakarta')::date = $2)
           AND ($3::text IS NULL OR status = $3)
         ORDER BY started_at DESC
         LIMIT $4 OFFSET $5"
    );
    let rows = sqlx::query_as::<_, ScanRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(date)
        .bind(status.map(CollectionStatus::as_str))
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count(
    pool: &PgPool,
    area_id: Uuid,
    date: Option<NaiveDate>,
    status: Option<CollectionStatus>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM collection_scans
         WHERE deleted = false
           AND area_id = $1
           AND ($2::date IS NULL OR
                (COALESCE(completed_at, started_at) AT TIME ZONE 'Asia/Jakarta')::date = $2)
           AND ($3::text IS NULL OR status = $3)",
    )
    .bind(area_id)
    .bind(date)
    .bind(status.map(CollectionStatus::as_str))
    .fetch_one(pool)
    .await
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<CollectionScan>, sqlx::Error> {
    let sql =
        format!("SELECT {SCAN_COLUMNS} FROM collection_scans WHERE id = $1 AND deleted = false");
    let row = sqlx::query_as::<_, ScanRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;

    decode_row(row)
}

pub async fn find_active(
    pool: &PgPool,
    user_id: Uuid,
    area_id: Uuid,
) -> Result<Option<CollectionScan>, sqlx::Error> {
    let sql = format!(
        "SELECT {SCAN_COLUMNS} FROM collection_scans
         WHERE deleted = false AND user_id = $1 AND area_id = $2 AND status = 'in_progress'
         ORDER BY started_at DESC
         LIMIT 1"
    );
    let row = sqlx::query_as::<_, ScanRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(area_id)
        .fetch_optional(pool)
        .await?;

    decode_row(row)
}

pub async fn insert_start(
    conn: &mut PgConnection,
    area_id: Uuid,
    user_id: Uuid,
    start_photo_key: &str,
    actor: &str,
) -> Result<CollectionScan, sqlx::Error> {
    let sql = format!(
        "INSERT INTO collection_scans (area_id, user_id, start_photo_key, created_by)
         VALUES ($1, $2, $3, $4)
         RETURNING {SCAN_COLUMNS}"
    );
    let row = sqlx::query_as::<_, ScanRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(user_id)
        .bind(start_photo_key)
        .bind(actor)
        .fetch_one(conn)
        .await?;

    CollectionScan::try_from(row).map_err(decode_error)
}

#[allow(clippy::too_many_arguments)]
pub async fn complete(
    conn: &mut PgConnection,
    id: Uuid,
    completion_photo_key: &str,
    estimated_volume: EstimatedVolume,
    volume_liters: i32,
    dominant_category: Option<WasteCategory>,
    actor: &str,
) -> Result<Option<CollectionScan>, sqlx::Error> {
    let sql = format!(
        "UPDATE collection_scans
         SET completed_at = now(),
             completion_photo_key = $2,
             estimated_volume = $3,
             volume_liters = $4,
             dominant_category = $5,
             status = 'completed',
             modified_by = $6,
             modified_at = now()
         WHERE id = $1 AND status = 'in_progress' AND deleted = false
         RETURNING {SCAN_COLUMNS}"
    );
    let row = sqlx::query_as::<_, ScanRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(completion_photo_key)
        .bind(estimated_volume.as_str())
        .bind(volume_liters)
        .bind(dominant_category.map(WasteCategory::as_str))
        .bind(actor)
        .fetch_optional(conn)
        .await?;

    decode_row(row)
}
