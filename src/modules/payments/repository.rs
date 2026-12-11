use chrono::{DateTime, Utc};
use sqlx::{Executor, FromRow, PgConnection, PgPool, Postgres};
use uuid::Uuid;

use crate::shared::period::Period;

use super::domain::{DuesPayment, PaymentMethod, PaymentStatus};

const PAYMENT_COLUMNS: &str = "id, area_id, user_id, user_name, user_address, period_month, period_year, amount, method, status, token, paid_at, confirmed_by, confirmed_at, rejection_reason";

#[derive(Debug, FromRow)]
struct PaymentRow {
    id: Uuid,
    area_id: Uuid,
    user_id: Uuid,
    user_name: String,
    user_address: String,
    period_month: i16,
    period_year: i16,
    amount: i32,
    method: String,
    status: String,
    token: Option<String>,
    paid_at: Option<DateTime<Utc>>,
    confirmed_by: Option<Uuid>,
    confirmed_at: Option<DateTime<Utc>>,
    rejection_reason: Option<String>,
}

#[derive(Debug, thiserror::Error)]
#[error("invalid dues payment value stored in database: {0}")]
struct InvalidPaymentValue(String);

impl TryFrom<PaymentRow> for DuesPayment {
    type Error = InvalidPaymentValue;

    fn try_from(row: PaymentRow) -> Result<Self, Self::Error> {
        let status = PaymentStatus::from_code(&row.status)
            .ok_or_else(|| InvalidPaymentValue(row.status.clone()))?;
        let method = PaymentMethod::from_code(&row.method)
            .ok_or_else(|| InvalidPaymentValue(row.method.clone()))?;
        let month = u8::try_from(row.period_month)
            .ok()
            .filter(|month| (1..=12).contains(month))
            .ok_or_else(|| InvalidPaymentValue(row.period_month.to_string()))?;

        Ok(Self {
            id: row.id,
            area_id: row.area_id,
            user_id: row.user_id,
            user_name: row.user_name,
            user_address: row.user_address,
            period: Period {
                year: row.period_year,
                month,
            },
            amount: row.amount,
            method,
            status,
            token: row.token,
            paid_at: row.paid_at,
            confirmed_by: row.confirmed_by,
            confirmed_at: row.confirmed_at,
            rejection_reason: row.rejection_reason,
        })
    }
}

fn decode_error(error: InvalidPaymentValue) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

fn decode_row(row: Option<PaymentRow>) -> Result<Option<DuesPayment>, sqlx::Error> {
    row.map(DuesPayment::try_from)
        .transpose()
        .map_err(decode_error)
}

fn decode_rows(rows: Vec<PaymentRow>) -> Result<Vec<DuesPayment>, sqlx::Error> {
    rows.into_iter()
        .map(DuesPayment::try_from)
        .collect::<Result<Vec<_>, _>>()
        .map_err(decode_error)
}

pub struct NewPayment<'a> {
    pub area_id: Uuid,
    pub user_id: Uuid,
    pub user_name: &'a str,
    pub user_address: &'a str,
    pub period: Period,
    pub amount: i32,
    pub token: &'a str,
    pub actor: &'a str,
}

pub async fn list(
    pool: &PgPool,
    area_id: Option<Uuid>,
    period: Option<Period>,
    status: Option<PaymentStatus>,
    limit: i64,
    offset: i64,
) -> Result<Vec<DuesPayment>, sqlx::Error> {
    let sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM dues_payments
         WHERE deleted = false
           AND ($1::uuid IS NULL OR area_id = $1)
           AND ($2::smallint IS NULL OR period_year = $2)
           AND ($3::smallint IS NULL OR period_month = $3)
           AND ($4::text IS NULL OR status = $4)
         ORDER BY user_name ASC, period_year DESC, period_month DESC
         LIMIT $5 OFFSET $6"
    );
    let rows = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(period.map(|period| period.year))
        .bind(period.map(|period| i16::from(period.month)))
        .bind(status.map(PaymentStatus::as_str))
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count(
    pool: &PgPool,
    area_id: Option<Uuid>,
    period: Option<Period>,
    status: Option<PaymentStatus>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM dues_payments
         WHERE deleted = false
           AND ($1::uuid IS NULL OR area_id = $1)
           AND ($2::smallint IS NULL OR period_year = $2)
           AND ($3::smallint IS NULL OR period_month = $3)
           AND ($4::text IS NULL OR status = $4)",
    )
    .bind(area_id)
    .bind(period.map(|period| period.year))
    .bind(period.map(|period| i16::from(period.month)))
    .bind(status.map(PaymentStatus::as_str))
    .fetch_one(pool)
    .await
}

pub async fn list_mine(
    pool: &PgPool,
    user_id: Uuid,
    year: Option<i16>,
    month: Option<u8>,
    limit: i64,
    offset: i64,
) -> Result<Vec<DuesPayment>, sqlx::Error> {
    let sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM dues_payments
         WHERE deleted = false
           AND user_id = $1
           AND ($2::smallint IS NULL OR period_year = $2)
           AND ($3::smallint IS NULL OR period_month = $3)
         ORDER BY period_year DESC, period_month DESC
         LIMIT $4 OFFSET $5"
    );
    let rows = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(year)
        .bind(month.map(i16::from))
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count_mine(
    pool: &PgPool,
    user_id: Uuid,
    year: Option<i16>,
    month: Option<u8>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM dues_payments
         WHERE deleted = false
           AND user_id = $1
           AND ($2::smallint IS NULL OR period_year = $2)
           AND ($3::smallint IS NULL OR period_month = $3)",
    )
    .bind(user_id)
    .bind(year)
    .bind(month.map(i16::from))
    .fetch_one(pool)
    .await
}

pub async fn list_pending(
    pool: &PgPool,
    area_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<DuesPayment>, sqlx::Error> {
    let sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM dues_payments
         WHERE deleted = false AND area_id = $1 AND status = 'pending'
         ORDER BY paid_at ASC NULLS LAST, user_name ASC
         LIMIT $2 OFFSET $3"
    );
    let rows = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(area_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    decode_rows(rows)
}

pub async fn count_pending(pool: &PgPool, area_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM dues_payments
         WHERE deleted = false AND area_id = $1 AND status = 'pending'",
    )
    .bind(area_id)
    .fetch_one(pool)
    .await
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<DuesPayment>, sqlx::Error> {
    let sql =
        format!("SELECT {PAYMENT_COLUMNS} FROM dues_payments WHERE id = $1 AND deleted = false");
    let row = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;

    decode_row(row)
}

pub async fn find_by_token(pool: &PgPool, token: &str) -> Result<Option<DuesPayment>, sqlx::Error> {
    let sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM dues_payments WHERE token = $1 AND deleted = false LIMIT 1"
    );
    let row = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(token)
        .fetch_optional(pool)
        .await?;

    decode_row(row)
}

pub async fn find_by_user_period<'e, E>(
    executor: E,
    user_id: Uuid,
    period: Period,
) -> Result<Option<DuesPayment>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM dues_payments
         WHERE deleted = false AND user_id = $1 AND period_year = $2 AND period_month = $3
         LIMIT 1"
    );
    let row = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(period.year)
        .bind(i16::from(period.month))
        .fetch_optional(executor)
        .await?;

    decode_row(row)
}

/// Highest numeric suffix already used for a period (monotonic, includes soft-deleted rows).
pub async fn max_token_sequence<'e, E>(executor: E, period: Period) -> Result<i32, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_scalar(
        "SELECT COALESCE(MAX(
            CASE WHEN token ~ '^TUN-[0-9]{4}-[0-9]{3,}$'
                 THEN split_part(token, '-', 3)::int
            END
         ), 0)
         FROM dues_payments
         WHERE period_year = $1 AND period_month = $2",
    )
    .bind(period.year)
    .bind(i16::from(period.month))
    .fetch_one(executor)
    .await
}

pub async fn insert(
    conn: &mut PgConnection,
    payment: &NewPayment<'_>,
) -> Result<DuesPayment, sqlx::Error> {
    let sql = format!(
        "INSERT INTO dues_payments
            (area_id, user_id, user_name, user_address, period_month, period_year,
             amount, method, status, token, paid_at, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'cash', 'pending', $8, now(), $9)
         RETURNING {PAYMENT_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(payment.area_id)
        .bind(payment.user_id)
        .bind(payment.user_name)
        .bind(payment.user_address)
        .bind(i16::from(payment.period.month))
        .bind(payment.period.year)
        .bind(payment.amount)
        .bind(payment.token)
        .bind(payment.actor)
        .fetch_one(conn)
        .await?;

    DuesPayment::try_from(row).map_err(decode_error)
}

pub async fn resubmit(
    conn: &mut PgConnection,
    id: Uuid,
    amount: i32,
    token: &str,
    actor: &str,
) -> Result<Option<DuesPayment>, sqlx::Error> {
    let sql = format!(
        "UPDATE dues_payments
         SET amount = $2, token = $3, status = 'pending', method = 'cash', paid_at = now(),
             confirmed_by = NULL, confirmed_at = NULL, rejection_reason = NULL,
             modified_by = $4, modified_at = now()
         WHERE id = $1 AND deleted = false AND status IN ('unpaid', 'rejected')
         RETURNING {PAYMENT_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(amount)
        .bind(token)
        .bind(actor)
        .fetch_optional(conn)
        .await?;

    decode_row(row)
}

pub async fn confirm(
    conn: &mut PgConnection,
    id: Uuid,
    leader_id: Uuid,
) -> Result<Option<DuesPayment>, sqlx::Error> {
    let sql = format!(
        "UPDATE dues_payments
         SET status = 'paid', confirmed_by = $2, confirmed_at = now(),
             modified_by = $2::text, modified_at = now()
         WHERE id = $1 AND status = 'pending' AND deleted = false
         RETURNING {PAYMENT_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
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
) -> Result<Option<DuesPayment>, sqlx::Error> {
    let sql = format!(
        "UPDATE dues_payments
         SET status = 'rejected', rejection_reason = $3,
             modified_by = $2::text, modified_at = now()
         WHERE id = $1 AND status = 'pending' AND deleted = false
         RETURNING {PAYMENT_COLUMNS}"
    );
    let row = sqlx::query_as::<_, PaymentRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(leader_id)
        .bind(reason)
        .fetch_optional(conn)
        .await?;

    decode_row(row)
}
