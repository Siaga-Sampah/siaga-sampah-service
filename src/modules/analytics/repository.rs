use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::period::Period;

pub async fn resident_count(pool: &PgPool, area_id: Option<Uuid>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)
         FROM user_residents ur
         JOIN areas a ON a.id = ur.area_id AND a.deleted = false
         WHERE ur.deleted = false
           AND ($1::uuid IS NULL OR ur.area_id = $1)",
    )
    .bind(area_id)
    .fetch_one(pool)
    .await
}

pub async fn paid_stats(
    pool: &PgPool,
    area_id: Option<Uuid>,
    period: Period,
) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(
        "SELECT count(*), COALESCE(SUM(dp.amount), 0)::bigint
         FROM dues_payments dp
         JOIN areas a ON a.id = dp.area_id AND a.deleted = false
         WHERE dp.deleted = false
           AND ($1::uuid IS NULL OR dp.area_id = $1)
           AND dp.period_year = $2
           AND dp.period_month = $3
           AND dp.status = 'paid'",
    )
    .bind(area_id)
    .bind(period.year)
    .bind(i16::from(period.month))
    .fetch_one(pool)
    .await
}

pub async fn unpaid_households(
    pool: &PgPool,
    area_id: Option<Uuid>,
    period: Period,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)
         FROM user_residents ur
         JOIN areas a ON a.id = ur.area_id AND a.deleted = false
         WHERE ur.deleted = false
           AND ($1::uuid IS NULL OR ur.area_id = $1)
           AND NOT EXISTS (
               SELECT 1 FROM dues_payments dp
               WHERE dp.user_id = ur.user_id
                 AND dp.deleted = false
                 AND dp.status = 'paid'
                 AND dp.period_year = $2
                 AND dp.period_month = $3
           )",
    )
    .bind(area_id)
    .bind(period.year)
    .bind(i16::from(period.month))
    .fetch_one(pool)
    .await
}

pub async fn routine_pickups(
    pool: &PgPool,
    area_id: Option<Uuid>,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)
         FROM collection_scans cs
         JOIN areas a ON a.id = cs.area_id AND a.deleted = false
         WHERE cs.deleted = false
           AND ($1::uuid IS NULL OR cs.area_id = $1)
           AND cs.status = 'completed'
           AND (cs.completed_at AT TIME ZONE 'Asia/Jakarta')::date >= $2
           AND (cs.completed_at AT TIME ZONE 'Asia/Jakarta')::date < $3",
    )
    .bind(area_id)
    .bind(start)
    .bind(end)
    .fetch_one(pool)
    .await
}

pub async fn extra_pickups(
    pool: &PgPool,
    area_id: Option<Uuid>,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)
         FROM pickup_requests pr
         JOIN areas a ON a.id = pr.area_id AND a.deleted = false
         WHERE pr.deleted = false
           AND ($1::uuid IS NULL OR pr.area_id = $1)
           AND pr.status = 'completed'
           AND (pr.completed_at AT TIME ZONE 'Asia/Jakarta')::date >= $2
           AND (pr.completed_at AT TIME ZONE 'Asia/Jakarta')::date < $3",
    )
    .bind(area_id)
    .bind(start)
    .bind(end)
    .fetch_one(pool)
    .await
}

pub async fn volume_by_category(
    pool: &PgPool,
    area_id: Option<Uuid>,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<Vec<(Option<String>, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT cs.dominant_category, COALESCE(SUM(cs.volume_liters), 0)::bigint
         FROM collection_scans cs
         JOIN areas a ON a.id = cs.area_id AND a.deleted = false
         WHERE cs.deleted = false
           AND ($1::uuid IS NULL OR cs.area_id = $1)
           AND cs.status = 'completed'
           AND (cs.completed_at AT TIME ZONE 'Asia/Jakarta')::date >= $2
           AND (cs.completed_at AT TIME ZONE 'Asia/Jakarta')::date < $3
         GROUP BY cs.dominant_category",
    )
    .bind(area_id)
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await
}

pub async fn deposit_total(
    pool: &PgPool,
    area_id: Option<Uuid>,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(ch.amount), 0)::bigint
         FROM cash_handovers ch
         JOIN areas a ON a.id = ch.area_id AND a.deleted = false
         WHERE ch.deleted = false
           AND ($1::uuid IS NULL OR ch.area_id = $1)
           AND ch.status = 'confirmed'
           AND (COALESCE(ch.confirmed_at, ch.submitted_at) AT TIME ZONE 'Asia/Jakarta')::date >= $2
           AND (COALESCE(ch.confirmed_at, ch.submitted_at) AT TIME ZONE 'Asia/Jakarta')::date < $3",
    )
    .bind(area_id)
    .bind(start)
    .bind(end)
    .fetch_one(pool)
    .await
}

/// 12-month trend inputs: `(period, pickup_count, volume_liters)`.
pub async fn trend_routine(
    pool: &PgPool,
    area_id: Option<Uuid>,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<Vec<(String, i64, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT to_char(cs.completed_at AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM'),
                count(*)::bigint,
                COALESCE(SUM(cs.volume_liters), 0)::bigint
         FROM collection_scans cs
         JOIN areas a ON a.id = cs.area_id AND a.deleted = false
         WHERE cs.deleted = false
           AND ($1::uuid IS NULL OR cs.area_id = $1)
           AND cs.status = 'completed'
           AND (cs.completed_at AT TIME ZONE 'Asia/Jakarta')::date >= $2
           AND (cs.completed_at AT TIME ZONE 'Asia/Jakarta')::date < $3
         GROUP BY 1
         ORDER BY 1",
    )
    .bind(area_id)
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await
}

/// 12-month trend inputs: `(period, pickup_count)`.
pub async fn trend_extra(
    pool: &PgPool,
    area_id: Option<Uuid>,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT to_char(pr.completed_at AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM'),
                count(*)::bigint
         FROM pickup_requests pr
         JOIN areas a ON a.id = pr.area_id AND a.deleted = false
         WHERE pr.deleted = false
           AND ($1::uuid IS NULL OR pr.area_id = $1)
           AND pr.status = 'completed'
           AND (pr.completed_at AT TIME ZONE 'Asia/Jakarta')::date >= $2
           AND (pr.completed_at AT TIME ZONE 'Asia/Jakarta')::date < $3
         GROUP BY 1
         ORDER BY 1",
    )
    .bind(area_id)
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await
}

/// 12-month trend inputs: `(period_year, period_month, dues_collected)`.
pub async fn trend_dues(
    pool: &PgPool,
    area_id: Option<Uuid>,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<Vec<(i16, i16, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT dp.period_year, dp.period_month, COALESCE(SUM(dp.amount), 0)::bigint
         FROM dues_payments dp
         JOIN areas a ON a.id = dp.area_id AND a.deleted = false
         WHERE dp.deleted = false
           AND ($1::uuid IS NULL OR dp.area_id = $1)
           AND dp.status = 'paid'
           AND make_date(dp.period_year::int, dp.period_month::int, 1) >= $2
           AND make_date(dp.period_year::int, dp.period_month::int, 1) < $3
         GROUP BY dp.period_year, dp.period_month",
    )
    .bind(area_id)
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await
}

/// `(area_id, rt_no)` for the admin breakdown.
pub async fn list_areas(
    pool: &PgPool,
    area_id: Option<Uuid>,
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, rt_no FROM areas
         WHERE deleted = false AND ($1::uuid IS NULL OR id = $1)
         ORDER BY rt_no ASC",
    )
    .bind(area_id)
    .fetch_all(pool)
    .await
}
