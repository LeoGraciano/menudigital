//! Print Job models and DTOs
//!
//! Print jobs are created when orders need to be printed to kitchen/bar printers.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Print job status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum PrintJobStatus {
    Pending,
    Printing,
    Printed,
    Failed,
}

impl std::fmt::Display for PrintJobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PrintJobStatus::Pending => write!(f, "pending"),
            PrintJobStatus::Printing => write!(f, "printing"),
            PrintJobStatus::Printed => write!(f, "printed"),
            PrintJobStatus::Failed => write!(f, "failed"),
        }
    }
}

/// Print Job entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PrintJob {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub order_id: Option<Uuid>,
    pub tab_id: Option<Uuid>,
    pub printer_name: String,
    pub content: String,
    pub status: Option<String>,
    pub attempts: Option<i32>,
    pub error_message: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub printed_at: Option<DateTime<Utc>>,
}

/// Request to create a print job
#[derive(Debug, Deserialize)]
pub struct CreatePrintJobRequest {
    pub unit_id: Uuid,
    pub order_id: Option<Uuid>,
    pub tab_id: Option<Uuid>,
    pub printer_name: String,
    pub content: String,
}

/// Request to update print job status
#[derive(Debug, Deserialize)]
pub struct UpdatePrintJobStatusRequest {
    pub status: PrintJobStatus,
    pub error_message: Option<String>,
}

/// Print Job response DTO
#[derive(Debug, Serialize)]
pub struct PrintJobResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub order_id: Option<Uuid>,
    pub tab_id: Option<Uuid>,
    pub printer_name: String,
    pub content: String,
    pub status: String,
    pub attempts: i32,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub printed_at: Option<DateTime<Utc>>,
}

impl From<PrintJob> for PrintJobResponse {
    fn from(job: PrintJob) -> Self {
        Self {
            id: job.id,
            tenant_id: job.tenant_id,
            unit_id: job.unit_id,
            order_id: job.order_id,
            tab_id: job.tab_id,
            printer_name: job.printer_name,
            content: job.content,
            status: job.status.unwrap_or_else(|| "pending".to_string()),
            attempts: job.attempts.unwrap_or(0),
            error_message: job.error_message,
            created_at: job.created_at.unwrap_or_else(Utc::now),
            printed_at: job.printed_at,
        }
    }
}

/// List response for print jobs
#[derive(Debug, Serialize)]
pub struct PrintJobListResponse {
    pub jobs: Vec<PrintJobResponse>,
    pub total: i64,
}

/// Query parameters for listing print jobs
#[derive(Debug, Deserialize, Default)]
pub struct PrintJobQuery {
    pub unit_id: Option<Uuid>,
    pub order_id: Option<Uuid>,
    pub tab_id: Option<Uuid>,
    pub printer_name: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
