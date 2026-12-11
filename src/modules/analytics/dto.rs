use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
pub struct AnalyticsQuery {
    pub period: String,
    pub area_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AnalyticsEnvelope {
    pub data: AnalyticsResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AnalyticsResponse {
    pub period: String,
    pub resident_count: i64,
    pub paid_households: i64,
    pub unpaid_households: i64,
    pub dues_collected: i64,
    pub dues_target: i64,
    pub routine_pickups: i64,
    pub extra_pickups: i64,
    pub total_volume: f64,
    pub organic_volume: f64,
    pub inorganic_volume: f64,
    pub mixed_volume: f64,
    pub deposit_total: i64,
    pub predicted_volume: Option<f64>,
    pub trend: Vec<TrendPoint>,
    pub area_breakdown: Vec<AreaBreakdown>,
}

impl AnalyticsResponse {
    pub fn is_empty(&self) -> bool {
        self.resident_count == 0
            && self.paid_households == 0
            && self.unpaid_households == 0
            && self.dues_collected == 0
            && self.routine_pickups == 0
            && self.extra_pickups == 0
            && self.total_volume == 0.0
            && self.deposit_total == 0
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrendPoint {
    pub period: String,
    pub pickup_count: i64,
    pub volume: f64,
    pub dues_collected: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AreaBreakdown {
    pub area_id: Uuid,
    pub rt_label: String,
    pub resident_count: i64,
    pub paid_households: i64,
    pub dues_collected: i64,
    pub dues_target: i64,
    pub pickup_count: i64,
    pub volume: f64,
}
