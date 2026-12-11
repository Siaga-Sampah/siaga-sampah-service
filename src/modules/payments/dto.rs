use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::payments::domain::{DuesPayment, PaymentMethod, PaymentStatus};
use crate::shared::clock::to_wib;
use crate::shared::response::PageMeta;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ListPaymentsQuery {
    pub area_id: Option<Uuid>,
    pub period: Option<String>,
    pub status: Option<PaymentStatus>,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct MinePaymentsQuery {
    pub year: Option<i16>,
    pub period: Option<String>,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct PendingPaymentsQuery {
    pub area_id: Uuid,
    #[serde(default = "crate::shared::pagination::default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "crate::shared::pagination::default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ByTokenQuery {
    pub token: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SubmitPaymentRequest {
    pub period: String,
    pub amount: i32,
    pub method: Option<PaymentMethod>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RejectPaymentRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaymentResponse {
    pub id: Uuid,
    pub area_id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    pub user_address: String,
    pub period: String,
    pub amount: i32,
    pub method: PaymentMethod,
    pub status: PaymentStatus,
    pub token: Option<String>,
    pub paid_at: Option<DateTime<FixedOffset>>,
    pub confirmed_by: Option<Uuid>,
    pub confirmed_at: Option<DateTime<FixedOffset>>,
    pub rejection_reason: Option<String>,
}

impl From<&DuesPayment> for PaymentResponse {
    fn from(payment: &DuesPayment) -> Self {
        Self {
            id: payment.id,
            area_id: payment.area_id,
            user_id: payment.user_id,
            user_name: payment.user_name.clone(),
            user_address: payment.user_address.clone(),
            period: payment.period.to_string(),
            amount: payment.amount,
            method: payment.method,
            status: payment.status,
            token: payment.token.clone(),
            paid_at: payment.paid_at.map(to_wib),
            confirmed_by: payment.confirmed_by,
            confirmed_at: payment.confirmed_at.map(to_wib),
            rejection_reason: payment.rejection_reason.clone(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaymentEnvelope {
    pub data: PaymentResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaymentListResponse {
    pub data: Vec<PaymentResponse>,
    pub meta: PageMeta,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReceiptResponse {
    pub transaction_id: Uuid,
    pub user_name: String,
    pub period_label: String,
    pub amount: i32,
    pub method: PaymentMethod,
    pub paid_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReceiptEnvelope {
    pub data: ReceiptResponse,
}
