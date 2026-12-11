use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::identity::extractor::ActiveUser;
use crate::shared::error::AppError;
use crate::shared::period::Period;
use crate::shared::role::Role;
use crate::shared::validation::validation_error;
use crate::state::AppState;

use super::dto::{AnalyticsEnvelope, AnalyticsQuery, AnalyticsResponse, AreaBreakdown, TrendPoint};
use super::repository;

pub const MONTHLY_DUES: i64 = 25_000;

pub async fn snapshot(
    state: &AppState,
    active: &ActiveUser,
    query: AnalyticsQuery,
) -> Result<AnalyticsEnvelope, AppError> {
    active.require_one_of(&[Role::Admin, Role::Leader, Role::Collector])?;

    let period = parse_period(&query.period)?;

    let area_id = if active.role().is_admin() {
        query.area_id
    } else {
        active.require_profile_complete()?;
        let area_id = query
            .area_id
            .ok_or_else(|| validation_error("area_id", "Area wajib diisi."))?;
        active.require_area(area_id)?;
        Some(area_id)
    };

    let mut data = build_snapshot(&state.pool, area_id, period).await?;

    if active.role().is_admin() && !data.is_empty() {
        data.area_breakdown = build_breakdown(&state.pool, area_id, period).await?;
    }

    Ok(AnalyticsEnvelope { data })
}

async fn build_snapshot(
    pool: &PgPool,
    area_id: Option<Uuid>,
    period: Period,
) -> Result<AnalyticsResponse, AppError> {
    let start = period.start_date();
    let end = period.end_date_exclusive();

    let (resident_count, paid, unpaid, routine, extra, categories, deposit_total) = tokio::try_join!(
        repository::resident_count(pool, area_id),
        repository::paid_stats(pool, area_id, period),
        repository::unpaid_households(pool, area_id, period),
        repository::routine_pickups(pool, area_id, start, end),
        repository::extra_pickups(pool, area_id, start, end),
        repository::volume_by_category(pool, area_id, start, end),
        repository::deposit_total(pool, area_id, start, end),
    )?;

    let (total_liters, organic, inorganic, mixed) = sum_categories(&categories);
    let trend = build_trend(pool, area_id, period).await?;
    let predicted_volume = trend.last().map(|point| point.volume);

    Ok(AnalyticsResponse {
        period: period.to_string(),
        resident_count,
        paid_households: paid.0,
        unpaid_households: unpaid,
        dues_collected: paid.1,
        dues_target: resident_count * MONTHLY_DUES,
        routine_pickups: routine,
        extra_pickups: extra,
        total_volume: to_cubic_meters(total_liters),
        organic_volume: to_cubic_meters(organic),
        inorganic_volume: to_cubic_meters(inorganic),
        mixed_volume: to_cubic_meters(mixed),
        deposit_total,
        predicted_volume,
        trend,
        area_breakdown: Vec::new(),
    })
}

async fn build_trend(
    pool: &PgPool,
    area_id: Option<Uuid>,
    period: Period,
) -> Result<Vec<TrendPoint>, AppError> {
    let start_period = period.add_months(-11);
    let start = start_period.start_date();
    let end = period.end_date_exclusive();

    let (routine, extra, dues) = tokio::try_join!(
        repository::trend_routine(pool, area_id, start, end),
        repository::trend_extra(pool, area_id, start, end),
        repository::trend_dues(pool, area_id, start, end),
    )?;

    let mut routine_map: HashMap<String, (i64, i64)> = routine
        .into_iter()
        .map(|(period, count, liters)| (period, (count, liters)))
        .collect();
    let mut extra_map: HashMap<String, i64> = extra.into_iter().collect();
    let mut dues_map: HashMap<String, i64> = dues
        .into_iter()
        .map(|(year, month, amount)| (format!("{year:04}-{month:02}"), amount))
        .collect();

    let mut points = Vec::new();

    for offset in 0..12 {
        let period = start_period.add_months(offset);
        let key = period.to_string();
        let (routine_count, liters) = routine_map.remove(&key).unwrap_or((0, 0));
        let extra_count = extra_map.remove(&key).unwrap_or(0);
        let dues_collected = dues_map.remove(&key).unwrap_or(0);
        let pickup_count = routine_count + extra_count;
        let volume = to_cubic_meters(liters);

        if pickup_count > 0 || volume > 0.0 || dues_collected > 0 {
            points.push(TrendPoint {
                period: key,
                pickup_count,
                volume,
                dues_collected,
            });
        }
    }

    Ok(points)
}

async fn build_breakdown(
    pool: &PgPool,
    area_id: Option<Uuid>,
    period: Period,
) -> Result<Vec<AreaBreakdown>, AppError> {
    let areas = repository::list_areas(pool, area_id).await?;
    let start = period.start_date();
    let end = period.end_date_exclusive();
    let mut rows = Vec::with_capacity(areas.len());

    for (area_id, rt_no) in areas {
        let (resident_count, paid, routine, extra, categories) = tokio::try_join!(
            repository::resident_count(pool, Some(area_id)),
            repository::paid_stats(pool, Some(area_id), period),
            repository::routine_pickups(pool, Some(area_id), start, end),
            repository::extra_pickups(pool, Some(area_id), start, end),
            repository::volume_by_category(pool, Some(area_id), start, end),
        )?;
        let (total_liters, _, _, _) = sum_categories(&categories);

        rows.push(AreaBreakdown {
            area_id,
            rt_label: format!("RT {rt_no}"),
            resident_count,
            paid_households: paid.0,
            dues_collected: paid.1,
            dues_target: resident_count * MONTHLY_DUES,
            pickup_count: routine + extra,
            volume: to_cubic_meters(total_liters),
        });
    }

    Ok(rows)
}

fn sum_categories(rows: &[(Option<String>, i64)]) -> (i64, i64, i64, i64) {
    let (mut total, mut organic, mut inorganic, mut mixed) = (0, 0, 0, 0);

    for (category, liters) in rows {
        total += liters;
        match category.as_deref() {
            Some("organic") => organic += liters,
            Some("inorganic") => inorganic += liters,
            Some("mixed") => mixed += liters,
            _ => {}
        }
    }

    (total, organic, inorganic, mixed)
}

fn to_cubic_meters(liters: i64) -> f64 {
    round3(liters as f64 / 1000.0)
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn parse_period(value: &str) -> Result<Period, AppError> {
    value.parse().map_err(|_| {
        validation_error(
            "period",
            "Periode harus menggunakan format YYYY-MM dengan bulan 01-12.",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{round3, sum_categories, to_cubic_meters};

    #[test]
    fn volumes_are_converted_to_cubic_meters() {
        assert_eq!(to_cubic_meters(4_280), 4.28);
        assert_eq!(to_cubic_meters(120), 0.12);
        assert_eq!(round3(1.23456), 1.235);
    }

    #[test]
    fn categories_are_summed_separately() {
        let rows = vec![
            (Some("organic".to_owned()), 120),
            (Some("inorganic".to_owned()), 80),
            (Some("mixed".to_owned()), 320),
            (None, 50),
        ];

        assert_eq!(sum_categories(&rows), (570, 120, 80, 320));
    }
}
