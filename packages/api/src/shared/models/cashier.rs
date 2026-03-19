//! Cashier Types
//!
//! Shared cashier (caixa) related types for both confirmation and full modes.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::tab::{TabStatus, TabType};

// ============================================================================
// Enums
// ============================================================================

/// Cashier operation mode
///
/// - `Confirmation`: External payment system, just confirm payment was made
/// - `Full`: System processes payments directly
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CashierMode {
    /// Confirmation mode: payment is done externally, system just confirms
    #[default]
    Confirmation,
    /// Full mode: system processes and records all payment details
    Full,
}

impl std::fmt::Display for CashierMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CashierMode::Confirmation => write!(f, "confirmation"),
            CashierMode::Full => write!(f, "full"),
        }
    }
}

impl std::str::FromStr for CashierMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "confirmation" => Ok(CashierMode::Confirmation),
            "full" => Ok(CashierMode::Full),
            _ => Err(format!("Invalid cashier mode: {}", s)),
        }
    }
}

impl CashierMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            CashierMode::Confirmation => "confirmation",
            CashierMode::Full => "full",
        }
    }

    /// Check if this is confirmation mode (external payment)
    pub fn is_confirmation(&self) -> bool {
        matches!(self, CashierMode::Confirmation)
    }

    /// Check if this is full mode (system processes payments)
    pub fn is_full(&self) -> bool {
        matches!(self, CashierMode::Full)
    }
}

/// Payment method hint for statistics (used in confirmation mode)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaymentMethodHint {
    Pix,
    Credit,
    Debit,
    Cash,
    Voucher,
    Other,
}

/// Payment method enum (used in full mode)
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

impl std::fmt::Display for PaymentMethodHint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentMethodHint::Pix => write!(f, "pix"),
            PaymentMethodHint::Credit => write!(f, "credit"),
            PaymentMethodHint::Debit => write!(f, "debit"),
            PaymentMethodHint::Cash => write!(f, "cash"),
            PaymentMethodHint::Voucher => write!(f, "voucher"),
            PaymentMethodHint::Other => write!(f, "other"),
        }
    }
}

impl std::str::FromStr for PaymentMethodHint {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pix" => Ok(PaymentMethodHint::Pix),
            "credit" => Ok(PaymentMethodHint::Credit),
            "debit" => Ok(PaymentMethodHint::Debit),
            "cash" => Ok(PaymentMethodHint::Cash),
            "voucher" => Ok(PaymentMethodHint::Voucher),
            "other" => Ok(PaymentMethodHint::Other),
            _ => Err(format!("Invalid payment method hint: {}", s)),
        }
    }
}

impl PaymentMethodHint {
    pub fn as_str(&self) -> &'static str {
        match self {
            PaymentMethodHint::Pix => "pix",
            PaymentMethodHint::Credit => "credit",
            PaymentMethodHint::Debit => "debit",
            PaymentMethodHint::Cash => "cash",
            PaymentMethodHint::Voucher => "voucher",
            PaymentMethodHint::Other => "other",
        }
    }

    /// Human-readable display name in Portuguese
    pub fn display_name(&self) -> &'static str {
        match self {
            PaymentMethodHint::Pix => "PIX",
            PaymentMethodHint::Credit => "Crédito",
            PaymentMethodHint::Debit => "Débito",
            PaymentMethodHint::Cash => "Dinheiro",
            PaymentMethodHint::Voucher => "Voucher",
            PaymentMethodHint::Other => "Outro",
        }
    }
}

// ============================================================================
// Response Types
// ============================================================================

/// Tab information for cashier display
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CashierTabResponse {
    pub id: String,
    pub unit_id: String,
    pub tab_number: String,
    pub tab_type: TabType,
    pub status: TabStatus,

    // Customer info
    pub customer_name: Option<String>,
    pub customer_count: i32,

    // Table info (if session-based)
    pub table_id: Option<String>,
    pub table_number: Option<String>,
    pub table_name: Option<String>,

    // Financial
    pub subtotal: Decimal,
    pub discount: Decimal,
    pub service_fee: Decimal,
    pub service_fee_pct: Decimal,
    pub total: Decimal,

    // Timing
    pub opened_at: String,
    pub paid_at: Option<String>,
    pub duration_minutes: i64,

    // Orders summary
    pub orders_count: i32,
    pub pending_orders_count: i32,

    // Payment info (for paid tabs)
    pub payment_confirmed_externally: bool,
    pub payment_method_hint: Option<PaymentMethodHint>,

    // Can reopen? (only within 30 min of payment)
    pub can_reopen: bool,
}

/// Response for GetCashierTabs server function
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CashierTabsResponse {
    pub tabs: Vec<CashierTabResponse>,
    pub cashier_mode: CashierMode,

    // Summary counts
    pub awaiting_payment_count: i32,
    pub open_count: i32,
    pub paid_today_count: i32,
}

/// Request to confirm external payment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmExternalPaymentRequest {
    pub tab_id: String,
    pub payment_method_hint: Option<PaymentMethodHint>,
}

/// Response after confirming payment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmPaymentResponse {
    pub success: bool,
    pub tab_id: String,
    pub message: String,
    pub session_closed: bool,
    pub table_freed: bool,
}

/// Request to reopen a recently closed tab
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReopenTabRequest {
    pub tab_id: String,
}

/// Response after reopening tab
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReopenTabResponse {
    pub success: bool,
    pub tab_id: String,
    pub message: String,
}

/// Order item for display in cashier modal
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CashierOrderItem {
    pub id: String,
    pub menu_item_name: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub notes: Option<String>,
}

/// Tab details for cashier modal (with items)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CashierTabDetails {
    #[serde(flatten)]
    pub tab: CashierTabResponse,
    pub items: Vec<CashierOrderItem>,
}

// ============================================================================
// Payment Types (Full Mode)
// ============================================================================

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

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod cashier_mode {
        use super::*;

        #[test]
        fn test_display() {
            assert_eq!(CashierMode::Confirmation.to_string(), "confirmation");
            assert_eq!(CashierMode::Full.to_string(), "full");
        }

        #[test]
        fn test_from_str() {
            assert_eq!(
                "confirmation".parse::<CashierMode>().unwrap(),
                CashierMode::Confirmation
            );
            assert_eq!("full".parse::<CashierMode>().unwrap(), CashierMode::Full);
        }

        #[test]
        fn test_from_str_case_insensitive() {
            assert_eq!(
                "CONFIRMATION".parse::<CashierMode>().unwrap(),
                CashierMode::Confirmation
            );
            assert_eq!("Full".parse::<CashierMode>().unwrap(), CashierMode::Full);
        }

        #[test]
        fn test_from_str_invalid() {
            assert!("invalid".parse::<CashierMode>().is_err());
            assert!("".parse::<CashierMode>().is_err());
        }

        #[test]
        fn test_as_str() {
            assert_eq!(CashierMode::Confirmation.as_str(), "confirmation");
            assert_eq!(CashierMode::Full.as_str(), "full");
        }

        #[test]
        fn test_default() {
            assert_eq!(CashierMode::default(), CashierMode::Confirmation);
        }

        #[test]
        fn test_is_confirmation() {
            assert!(CashierMode::Confirmation.is_confirmation());
            assert!(!CashierMode::Full.is_confirmation());
        }

        #[test]
        fn test_is_full() {
            assert!(CashierMode::Full.is_full());
            assert!(!CashierMode::Confirmation.is_full());
        }

        #[test]
        fn test_serde_roundtrip() {
            for mode in [CashierMode::Confirmation, CashierMode::Full] {
                let json = serde_json::to_string(&mode).unwrap();
                let deserialized: CashierMode = serde_json::from_str(&json).unwrap();
                assert_eq!(mode, deserialized);
            }
        }
    }

    mod payment_method_hint {
        use super::*;

        #[test]
        fn test_display() {
            assert_eq!(PaymentMethodHint::Pix.to_string(), "pix");
            assert_eq!(PaymentMethodHint::Credit.to_string(), "credit");
            assert_eq!(PaymentMethodHint::Debit.to_string(), "debit");
            assert_eq!(PaymentMethodHint::Cash.to_string(), "cash");
            assert_eq!(PaymentMethodHint::Voucher.to_string(), "voucher");
            assert_eq!(PaymentMethodHint::Other.to_string(), "other");
        }

        #[test]
        fn test_from_str() {
            assert_eq!(
                "pix".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Pix
            );
            assert_eq!(
                "credit".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Credit
            );
            assert_eq!(
                "debit".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Debit
            );
            assert_eq!(
                "cash".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Cash
            );
            assert_eq!(
                "voucher".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Voucher
            );
            assert_eq!(
                "other".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Other
            );
        }

        #[test]
        fn test_from_str_case_insensitive() {
            assert_eq!(
                "PIX".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Pix
            );
            assert_eq!(
                "Credit".parse::<PaymentMethodHint>().unwrap(),
                PaymentMethodHint::Credit
            );
        }

        #[test]
        fn test_from_str_invalid() {
            assert!("invalid".parse::<PaymentMethodHint>().is_err());
            assert!("".parse::<PaymentMethodHint>().is_err());
        }

        #[test]
        fn test_as_str() {
            assert_eq!(PaymentMethodHint::Pix.as_str(), "pix");
            assert_eq!(PaymentMethodHint::Credit.as_str(), "credit");
            assert_eq!(PaymentMethodHint::Debit.as_str(), "debit");
            assert_eq!(PaymentMethodHint::Cash.as_str(), "cash");
            assert_eq!(PaymentMethodHint::Voucher.as_str(), "voucher");
            assert_eq!(PaymentMethodHint::Other.as_str(), "other");
        }

        #[test]
        fn test_serde_roundtrip() {
            let methods = [
                PaymentMethodHint::Pix,
                PaymentMethodHint::Credit,
                PaymentMethodHint::Debit,
                PaymentMethodHint::Cash,
                PaymentMethodHint::Voucher,
                PaymentMethodHint::Other,
            ];

            for method in methods {
                let json = serde_json::to_string(&method).unwrap();
                let deserialized: PaymentMethodHint = serde_json::from_str(&json).unwrap();
                assert_eq!(method, deserialized);
            }
        }
    }
}
