use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::domain::Resident;

#[derive(Debug, FromRow)]
struct ResidentRow {
    id: Uuid,
    user_id: Uuid,
    area_id: Uuid,
    login_qr_id: Uuid,
    name: Option<String>,
    photo_key: Option<String>,
    address: Option<String>,
    family_count: i16,
    created_at: DateTime<Utc>,
}

impl From<ResidentRow> for Resident {
    fn from(row: ResidentRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            area_id: row.area_id,
            login_qr_id: row.login_qr_id,
            name: row.name,
            photo_key: row.photo_key,
            address: row.address,
            family_count: row.family_count,
            created_at: row.created_at,
        }
    }
}

const RESIDENT_COLUMNS: &str = "ur.id, ur.user_id, ur.area_id, ur.login_qr_id, ur.name, ur.photo_key, ur.address, ur.family_count, ur.created_at";

pub async fn list(
    pool: &PgPool,
    area_id: Uuid,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Resident>, sqlx::Error> {
    let sql = format!(
        "SELECT {RESIDENT_COLUMNS}
         FROM user_residents ur
         JOIN users u ON u.id = ur.user_id AND u.deleted = false
         WHERE ur.deleted = false
           AND ur.area_id = $1
           AND ($2::text IS NULL OR (
                ur.name ILIKE '%' || $2 || '%' OR
                ur.address ILIKE '%' || $2 || '%'
           ))
         ORDER BY ur.name ASC NULLS LAST, ur.created_at ASC
         LIMIT $3 OFFSET $4"
    );
    let rows = sqlx::query_as::<_, ResidentRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(search)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(Resident::from).collect())
}

pub async fn count(pool: &PgPool, area_id: Uuid, search: Option<&str>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)
         FROM user_residents ur
         JOIN users u ON u.id = ur.user_id AND u.deleted = false
         WHERE ur.deleted = false
           AND ur.area_id = $1
           AND ($2::text IS NULL OR (
                ur.name ILIKE '%' || $2 || '%' OR
                ur.address ILIKE '%' || $2 || '%'
           ))",
    )
    .bind(area_id)
    .bind(search)
    .fetch_one(pool)
    .await
}

pub async fn find_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Resident>, sqlx::Error> {
    let sql = format!(
        "SELECT {RESIDENT_COLUMNS}
         FROM user_residents ur
         JOIN users u ON u.id = ur.user_id AND u.deleted = false
         WHERE ur.user_id = $1 AND ur.deleted = false"
    );
    let row = sqlx::query_as::<_, ResidentRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(Resident::from))
}

pub async fn create(
    conn: &mut PgConnection,
    role_id: Uuid,
    area_id: Uuid,
    login_qr_id: Uuid,
    actor: &str,
) -> Result<Resident, sqlx::Error> {
    let row = sqlx::query_as::<_, ResidentRow>(
        "WITH new_user AS (
            INSERT INTO users (role_id, created_by) VALUES ($1, $4) RETURNING id
         )
         INSERT INTO user_residents (user_id, area_id, login_qr_id, created_by)
         SELECT id, $2, $3, $4 FROM new_user
         RETURNING id, user_id, area_id, login_qr_id, name, photo_key, address,
                   family_count, created_at",
    )
    .bind(role_id)
    .bind(area_id)
    .bind(login_qr_id)
    .bind(actor)
    .fetch_one(conn)
    .await?;

    Ok(row.into())
}

pub async fn has_references(conn: &mut PgConnection, user_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT
            EXISTS (SELECT 1 FROM pickup_requests WHERE user_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM dues_payments WHERE user_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM cash_handovers WHERE giver_id = $1 AND deleted = false)
         OR EXISTS (SELECT 1 FROM cash_handovers WHERE recipient_id = $1 AND deleted = false)",
    )
    .bind(user_id)
    .fetch_one(conn)
    .await
}

pub async fn soft_delete(
    conn: &mut PgConnection,
    user_id: Uuid,
    actor: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE user_residents
         SET deleted = true, deleted_by = $2, deleted_at = now(),
             modified_by = $2, modified_at = now()
         WHERE user_id = $1 AND deleted = false",
    )
    .bind(user_id)
    .bind(actor)
    .execute(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE users
         SET deleted = true, deleted_by = $2, deleted_at = now(),
             modified_by = $2, modified_at = now()
         WHERE id = $1 AND deleted = false",
    )
    .bind(user_id)
    .bind(actor)
    .execute(conn)
    .await?;

    Ok(())
}
