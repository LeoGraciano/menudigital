//! Table Types
//!
//! Shared table related types.

use serde::{Deserialize, Serialize};

/// Table status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TableStatus {
    /// Table available for new customers
    #[default]
    Available,
    /// Table occupied (has active session)
    Occupied,
    /// Table reserved
    Reserved,
    /// Table inactive (maintenance, etc)
    Inactive,
}

impl TableStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TableStatus::Available => "available",
            TableStatus::Occupied => "occupied",
            TableStatus::Reserved => "reserved",
            TableStatus::Inactive => "inactive",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "available" => Some(TableStatus::Available),
            "occupied" => Some(TableStatus::Occupied),
            "reserved" => Some(TableStatus::Reserved),
            "inactive" => Some(TableStatus::Inactive),
            _ => None,
        }
    }

    /// Check if table can accept new customers
    pub fn can_accept_customers(&self) -> bool {
        matches!(self, TableStatus::Available)
    }
}

impl std::fmt::Display for TableStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for TableStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        TableStatus::from_str(s).ok_or_else(|| format!("Invalid table status: {}", s))
    }
}
