use chrono::{DateTime, Utc};
use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use super::domain::Area;

#[derive(Debug, FromRow)]
struct AreaRow {
    id: Uuid,
    area_qr_id: Uuid,
    rt_no: String,
    rw_no: String,
    sub_district: String,
    district: String,
    city: String,
    active: bool,
    created_at: DateTime<Utc>,
}

impl From<AreaRow> for Area {
    fn from(row: AreaRow) -> Self {
        Self {
            id: row.id,
            area_qr_id: row.area_qr_id,
            rt_no: row.rt_no,
            rw_no: row.rw_no,
            sub_district: row.sub_district,
            district: row.district,
            city: row.city,
            active: row.active,
            created_at: row.created_at,
        }
    }
}

const AREA_COLUMNS: &str =
    "id, area_qr_id, rt_no, rw_no, sub_district, district, city, active, created_at";

pub async fn list(
    pool: &PgPool,
    search: Option<&str>,
    active: Option<bool>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Area>, sqlx::Error> {
    let sql = format!(
        "SELECT {AREA_COLUMNS} FROM areas
         WHERE deleted = false
           AND ($1::text IS NULL OR (
                rt_no ILIKE '%' || $1 || '%' OR
                rw_no ILIKE '%' || $1 || '%' OR
                sub_district ILIKE '%' || $1 || '%' OR
                district ILIKE '%' || $1 || '%' OR
                city ILIKE '%' || $1 || '%'
           ))
           AND ($2::boolean IS NULL OR active = $2)
         ORDER BY created_at DESC, id DESC
         LIMIT $3 OFFSET $4"
    );

    let rows = sqlx::query_as::<_, AreaRow>(sqlx::AssertSqlSafe(sql))
        .bind(search)
        .bind(active)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(Area::from).collect())
}

pub async fn count(
    pool: &PgPool,
    search: Option<&str>,
    active: Option<bool>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM areas
         WHERE deleted = false
           AND ($1::text IS NULL OR (
                rt_no ILIKE '%' || $1 || '%' OR
                rw_no ILIKE '%' || $1 || '%' OR
                sub_district ILIKE '%' || $1 || '%' OR
                district ILIKE '%' || $1 || '%' OR
                city ILIKE '%' || $1 || '%'
           ))
           AND ($2::boolean IS NULL OR active = $2)",
    )
    .bind(search)
    .bind(active)
    .fetch_one(pool)
    .await
}

pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> Result<Option<Area>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let sql = format!("SELECT {AREA_COLUMNS} FROM areas WHERE id = $1 AND deleted = false");
    let row = sqlx::query_as::<_, AreaRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;

    Ok(row.map(Area::from))
}

pub async fn find_by_area_qr_id(
    pool: &PgPool,
    area_qr_id: Uuid,
) -> Result<Option<Area>, sqlx::Error> {
    let sql = format!("SELECT {AREA_COLUMNS} FROM areas WHERE area_qr_id = $1 AND deleted = false");
    let row = sqlx::query_as::<_, AreaRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_qr_id)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(Area::from))
}

pub async fn insert(
    conn: &mut sqlx::PgConnection,
    area_qr_id: Uuid,
    fields: &super::domain::AreaFields,
    actor: &str,
) -> Result<Area, sqlx::Error> {
    let sql = format!(
        "INSERT INTO areas (area_qr_id, rt_no, rw_no, sub_district, district, city, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {AREA_COLUMNS}"
    );
    let row = sqlx::query_as::<_, AreaRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_qr_id)
        .bind(&fields.rt_no)
        .bind(&fields.rw_no)
        .bind(&fields.sub_district)
        .bind(&fields.district)
        .bind(&fields.city)
        .bind(actor)
        .fetch_one(conn)
        .await?;

    Ok(row.into())
}

pub async fn update(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
    fields: Option<&super::domain::AreaFields>,
    active: Option<bool>,
    actor: &str,
) -> Result<Option<Area>, sqlx::Error> {
    let sql = format!(
        "UPDATE areas
         SET rt_no = COALESCE($2, rt_no),
             rw_no = COALESCE($3, rw_no),
             sub_district = COALESCE($4, sub_district),
             district = COALESCE($5, district),
             city = COALESCE($6, city),
             active = COALESCE($7, active),
             modified_by = $8,
             modified_at = now()
         WHERE id = $1 AND deleted = false
         RETURNING {AREA_COLUMNS}"
    );
    let row = sqlx::query_as::<_, AreaRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(fields.map(|fields| fields.rt_no.as_str()))
        .bind(fields.map(|fields| fields.rw_no.as_str()))
        .bind(fields.map(|fields| fields.sub_district.as_str()))
        .bind(fields.map(|fields| fields.district.as_str()))
        .bind(fields.map(|fields| fields.city.as_str()))
        .bind(active)
        .bind(actor)
        .fetch_optional(conn)
        .await?;

    Ok(row.map(Area::from))
}

pub async fn regenerate_qr(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
    new_area_qr_id: Uuid,
    actor: &str,
) -> Result<Option<Area>, sqlx::Error> {
    let sql = format!(
        "UPDATE areas
         SET area_qr_id = $2, modified_by = $3, modified_at = now()
         WHERE id = $1 AND deleted = false
         RETURNING {AREA_COLUMNS}"
    );
    let row = sqlx::query_as::<_, AreaRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(new_area_qr_id)
        .bind(actor)
        .fetch_optional(conn)
        .await?;

    Ok(row.map(Area::from))
}

pub async fn soft_delete(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
    actor: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE areas
         SET deleted = true, deleted_by = $2, deleted_at = now(), modified_by = $2, modified_at = now()
         WHERE id = $1 AND deleted = false",
    )
    .bind(id)
    .bind(actor)
    .execute(conn)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn has_references(
    conn: &mut sqlx::PgConnection,
    area_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT
            EXISTS (SELECT 1 FROM user_leaders WHERE area_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM user_collectors WHERE area_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM user_residents WHERE area_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM pickup_requests WHERE area_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM collection_scans WHERE area_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM dues_payments WHERE area_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM cash_handovers WHERE area_id = $1 AND deleted = false)",
    )
    .bind(area_id)
    .fetch_one(conn)
    .await
}
