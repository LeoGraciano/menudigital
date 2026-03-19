//! Payment Model
//!
//! Represents a payment record for a tab.
//! Used in Full Mode cashier operations.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Payment method enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PaymentMethod {
    #[default]
    Cash,
    Pix,
    Credit,
    Debit,
    Voucher,
    Courtesy,
    Other,
}

impl std::fmt::Display for PaymentMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentMethod::Cash => write!(f, "cash"),
            PaymentMethod::Pix => write!(f, "pix"),
            PaymentMethod::Credit => write!(f, "credit"),
            PaymentMethod::Debit => write!(f, "debit"),
            PaymentMethod::Voucher => write!(f, "voucher"),
            PaymentMethod::Courtesy => write!(f, "courtesy"),
            PaymentMethod::Other => write!(f, "other"),
        }
    }
}

impl std::str::FromStr for PaymentMethod {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "cash" | "dinheiro" => Ok(PaymentMethod::Cash),
            "pix" => Ok(PaymentMethod::Pix),
            "credit" | "credito" | "crédito" => Ok(PaymentMethod::Credit),
            "debit" | "debito" | "débito" => Ok(PaymentMethod::Debit),
            "voucher" | "vale" => Ok(PaymentMethod::Voucher),
            "courtesy" | "cortesia" => Ok(PaymentMethod::Courtesy),
            "other" | "outro" => Ok(PaymentMethod::Other),
            _ => Err(format!("Invalid payment method: {}", s)),
        }
    }
}

impl PaymentMethod {
    pub fn display_name(&self) -> &'static str {
        match self {
            PaymentMethod::Cash => "Dinheiro",
            PaymentMethod::Pix => "PIX",
            PaymentMethod::Credit => "Crédito",
            PaymentMethod::Debit => "Débito",
            PaymentMethod::Voucher => "Voucher",
            PaymentMethod::Courtesy => "Cortesia",
            PaymentMethod::Other => "Outro",
        }
    }

    pub fn all() -> Vec<PaymentMethod> {
        vec![
            PaymentMethod::Cash,
            PaymentMethod::Pix,
            PaymentMethod::Credit,
            PaymentMethod::Debit,
            PaymentMethod::Voucher,
            PaymentMethod::Courtesy,
            PaymentMethod::Other,
        ]
    }
}

/// Payment status enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PaymentStatus {
    #[default]
    Pending,
    Approved,
    Rejected,
    Refunded,
    Cancelled,
}

impl std::fmt::Display for PaymentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentStatus::Pending => write!(f, "pending"),
            PaymentStatus::Approved => write!(f, "approved"),
            PaymentStatus::Rejected => write!(f, "rejected"),
            PaymentStatus::Refunded => write!(f, "refunded"),
            PaymentStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for PaymentStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(PaymentStatus::Pending),
            "approved" => Ok(PaymentStatus::Approved),
            "rejected" => Ok(PaymentStatus::Rejected),
            "refunded" => Ok(PaymentStatus::Refunded),
            "cancelled" => Ok(PaymentStatus::Cancelled),
            _ => Err(format!("Invalid payment status: {}", s)),
        }
    }
}

/// Payment entity from database
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub tab_id: Uuid,
    pub order_id: Option<Uuid>,
    pub amount: Decimal,
    pub method: String,
    pub status: String,
    pub gateway_transaction_id: Option<String>,
    pub gateway_response: Option<serde_json::Value>,
    pub installments: Option<i32>,
    pub card_brand: Option<String>,
    pub operator_id: Option<Uuid>,
    pub is_external_confirmation: bool,
    pub notes: Option<String>,
    pub change_amount: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Input for creating a payment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePaymentInput {
    pub tab_id: String,
    pub amount: Decimal,
    pub method: PaymentMethod,
    pub received_amount: Option<Decimal>, // For cash - to calculate change
    pub installments: Option<i32>,        // For credit card
    pub card_brand: Option<String>,       // For credit/debit
    pub notes: Option<String>,
}

/// Response after processing payment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentResult {
    pub success: bool,
    pub payment_id: String,
    pub tab_id: String,
    pub change_amount: Decimal,
    pub message: String,
    pub tab_fully_paid: bool,
    pub session_closed: bool,
    pub table_freed: bool,
}

/// Summary of payments for a tab
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabPaymentSummary {
    pub tab_id: String,
    pub total_amount: Decimal,
    pub paid_amount: Decimal,
    pub remaining_amount: Decimal,
    pub payments: Vec<PaymentInfo>,
    pub is_fully_paid: bool,
}

/// Payment info for display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentInfo {
    pub id: String,
    pub amount: Decimal,
    pub method: String,
    pub method_display: String,
    pub status: String,
    pub change_amount: Decimal,
    pub installments: Option<i32>,
    pub card_brand: Option<String>,
    pub created_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_method_from_str() {
        assert_eq!(
            "cash".parse::<PaymentMethod>().unwrap(),
            PaymentMethod::Cash
        );
        assert_eq!("pix".parse::<PaymentMethod>().unwrap(), PaymentMethod::Pix);
        assert_eq!(
            "credit".parse::<PaymentMethod>().unwrap(),
            PaymentMethod::Credit
        );
        assert_eq!(
            "debit".parse::<PaymentMethod>().unwrap(),
            PaymentMethod::Debit
        );
    }

    #[test]
    fn test_payment_method_display() {
        assert_eq!(PaymentMethod::Cash.to_string(), "cash");
        assert_eq!(PaymentMethod::Pix.to_string(), "pix");
    }

    #[test]
    fn test_payment_status_from_str() {
        assert_eq!(
            "pending".parse::<PaymentStatus>().unwrap(),
            PaymentStatus::Pending
        );
        assert_eq!(
            "approved".parse::<PaymentStatus>().unwrap(),
            PaymentStatus::Approved
        );
    }
}
