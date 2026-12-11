use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::period::Period;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Unpaid,
    Pending,
    Paid,
    Rejected,
}

impl PaymentStatus {
    pub const ALL: [Self; 4] = [Self::Unpaid, Self::Pending, Self::Paid, Self::Rejected];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unpaid => "unpaid",
            Self::Pending => "pending",
            Self::Paid => "paid",
            Self::Rejected => "rejected",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == code)
    }

    pub const fn blocks_resubmit(self) -> bool {
        matches!(self, Self::Pending | Self::Paid)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    BankTransfer,
    Qris,
}

impl PaymentMethod {
    pub const ALL: [Self; 3] = [Self::Cash, Self::BankTransfer, Self::Qris];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cash => "cash",
            Self::BankTransfer => "bank_transfer",
            Self::Qris => "qris",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|method| method.as_str() == code)
    }
}

#[derive(Debug, Clone)]
pub struct DuesPayment {
    pub id: Uuid,
    pub area_id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    pub user_address: String,
    pub period: Period,
    pub amount: i32,
    pub method: PaymentMethod,
    pub status: PaymentStatus,
    pub token: Option<String>,
    pub paid_at: Option<DateTime<Utc>>,
    pub confirmed_by: Option<Uuid>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
}
