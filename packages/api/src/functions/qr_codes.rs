//! QR Code Admin Server Functions
//!
//! Server functions for managing QR codes (wristbands, table QRs, etc.)
//! Used in bar/pub mode where physical identifiers track customer tabs.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
use crate::middleware::auth::extract_auth;

// ============================================================================
// DTOs
// ============================================================================

/// QR Code data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminQrCode {
    pub id: String,
    pub code: String,
    pub qr_hash: String,
    pub qr_type: String,
    pub category: Option<String>,
    pub batch: Option<String>,
    pub status: String,
    pub current_tab_id: Option<String>,
    pub created_at: Option<String>,
    pub activated_at: Option<String>,
}

/// Input for creating a batch of QR codes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQrCodeBatchInput {
    pub unit_id: String,
    pub prefix: String,
    pub start_number: i32,
    pub end_number: i32,
    pub qr_type: String,
    pub category: Option<String>,
    pub batch_label: Option<String>,
}

/// Input to activate/deactivate a list of QR codes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrCodeIdsInput {
    pub unit_id: String,
    pub qr_code_ids: Vec<String>,
}

/// Input to update QR code status (lost/damaged/retired)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateQrCodeStatusInput {
    pub unit_id: String,
    pub qr_code_id: String,
    pub status: String,
    pub notes: Option<String>,
}

/// Stats summary for QR codes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminQrCodeStats {
    pub total: i64,
    pub inactive: i64,
    pub ready: i64,
    pub in_use: i64,
    pub lost: i64,
    pub damaged: i64,
    pub retired: i64,
}

// ============================================================================
// Server Functions
// ============================================================================

/// List all QR codes for a unit
#[server]
pub async fn get_admin_qr_codes(
    unit_id: String,
    status_filter: Option<String>,
) -> Result<Vec<AdminQrCode>, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::qr_code::QrCodeFilters,
        repositories::{qr_code_repository, unit_repository},
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let unit_uuid = Uuid::parse_str(&unit_id)
        .map_err(|_| ServerFnError::new("Invalid unit ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify unit belongs to tenant
    unit_repository::find_by_id(&pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Unit not found"))?;

    let filters = QrCodeFilters {
        status: status_filter,
        qr_type: None,
        category: None,
        batch: None,
        limit: 500,
        offset: 0,
    };

    let (qr_codes, _total) = qr_code_repository::find_by_unit(&pool, tenant_id, unit_uuid, &filters)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let result = qr_codes
        .into_iter()
        .map(|q| AdminQrCode {
            id: q.id.to_string(),
            code: q.code,
            qr_hash: q.qr_hash,
            qr_type: q.qr_type,
            category: q.category,
            batch: q.batch,
            status: q.status,
            current_tab_id: q.current_tab_id.map(|id| id.to_string()),
            created_at: q.created_at.map(|d| d.to_rfc3339()),
            activated_at: q.activated_at.map(|d| d.to_rfc3339()),
        })
        .collect();

    Ok(result)
}

/// Get QR code stats for a unit
#[server]
pub async fn get_qr_code_stats(unit_id: String) -> Result<AdminQrCodeStats, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::{qr_code_repository, unit_repository},
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let unit_uuid = Uuid::parse_str(&unit_id)
        .map_err(|_| ServerFnError::new("Invalid unit ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(&pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Unit not found"))?;

    let (total, by_status_vec, _) =
        qr_code_repository::get_stats(&pool, tenant_id, unit_uuid)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut stats = AdminQrCodeStats {
        total,
        inactive: 0,
        ready: 0,
        in_use: 0,
        lost: 0,
        damaged: 0,
        retired: 0,
    };

    for (status, count) in by_status_vec {
        match status.as_str() {
            "inactive" => stats.inactive = count,
            "ready" => stats.ready = count,
            "in_use" => stats.in_use = count,
            "lost" => stats.lost = count,
            "damaged" => stats.damaged = count,
            "retired" => stats.retired = count,
            _ => {}
        }
    }

    Ok(stats)
}

/// Create a batch of QR codes (inactive by default)
#[server]
pub async fn create_qr_code_batch(
    input: CreateQrCodeBatchInput,
) -> Result<Vec<AdminQrCode>, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::qr_code::CreateQrCodeBatchRequest,
        repositories::unit_repository,
        services::qr_code_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let unit_uuid = Uuid::parse_str(&input.unit_id)
        .map_err(|_| ServerFnError::new("Invalid unit ID"))?;

    if input.end_number < input.start_number {
        return Err(ServerFnError::new("end_number must be >= start_number"));
    }
    if input.end_number - input.start_number > 999 {
        return Err(ServerFnError::new("Batch size cannot exceed 1000"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(&pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Unit not found"))?;

    let request = CreateQrCodeBatchRequest {
        prefix: input.prefix,
        start_number: input.start_number,
        end_number: input.end_number,
        qr_type: input.qr_type,
        category: input.category,
        batch: input.batch_label,
    };

    let resp = qr_code_service::create_qr_code_batch(&pool, tenant_id, unit_uuid, request)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let result = resp
        .qr_codes
        .into_iter()
        .map(|q| AdminQrCode {
            id: q.id.to_string(),
            code: q.code,
            qr_hash: q.qr_hash,
            qr_type: q.qr_type,
            category: q.category,
            batch: q.batch,
            status: q.status,
            current_tab_id: q.current_tab_id.map(|id| id.to_string()),
            created_at: q.created_at.map(|d| d.to_rfc3339()),
            activated_at: q.activated_at.map(|d| d.to_rfc3339()),
        })
        .collect();

    Ok(result)
}

/// Activate a list of QR codes (inactive → ready)
#[server]
pub async fn activate_qr_codes(input: QrCodeIdsInput) -> Result<usize, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::qr_code::{ActivateQrCodesRequest, ActivateQrCodesByIdsRequest},
        repositories::unit_repository,
        services::qr_code_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let unit_uuid = Uuid::parse_str(&input.unit_id)
        .map_err(|_| ServerFnError::new("Invalid unit ID"))?;

    let ids: Vec<Uuid> = input
        .qr_code_ids
        .iter()
        .map(|s| Uuid::parse_str(s).map_err(|_| ServerFnError::new("Invalid QR code ID")))
        .collect::<Result<_, _>>()?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(&pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Unit not found"))?;

    let resp = qr_code_service::activate_qr_codes(
        &pool,
        tenant_id,
        unit_uuid,
        user_id,
        ActivateQrCodesRequest::ByIds(ActivateQrCodesByIdsRequest { qr_code_ids: ids }),
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(resp.count)
}

/// Deactivate a list of QR codes (ready → inactive)
#[server]
pub async fn deactivate_qr_codes(input: QrCodeIdsInput) -> Result<usize, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::qr_code::DeactivateQrCodesRequest,
        repositories::unit_repository,
        services::qr_code_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let unit_uuid = Uuid::parse_str(&input.unit_id)
        .map_err(|_| ServerFnError::new("Invalid unit ID"))?;

    let ids: Vec<Uuid> = input
        .qr_code_ids
        .iter()
        .map(|s| Uuid::parse_str(s).map_err(|_| ServerFnError::new("Invalid QR code ID")))
        .collect::<Result<_, _>>()?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(&pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Unit not found"))?;

    let resp = qr_code_service::deactivate_qr_codes(
        &pool,
        tenant_id,
        unit_uuid,
        user_id,
        DeactivateQrCodesRequest {
            qr_code_ids: Some(ids),
            all_ready: false,
        },
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(resp.count)
}

/// Update QR code status (lost / damaged / retired)
#[server]
pub async fn update_qr_code_status(
    input: UpdateQrCodeStatusInput,
) -> Result<AdminQrCode, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::qr_code::UpdateQrCodeStatusRequest,
        repositories::unit_repository,
        services::qr_code_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let unit_uuid = Uuid::parse_str(&input.unit_id)
        .map_err(|_| ServerFnError::new("Invalid unit ID"))?;
    let qr_uuid = Uuid::parse_str(&input.qr_code_id)
        .map_err(|_| ServerFnError::new("Invalid QR code ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(&pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Unit not found"))?;

    let resp = qr_code_service::update_qr_code_status(
        &pool,
        tenant_id,
        qr_uuid,
        user_id,
        UpdateQrCodeStatusRequest {
            status: input.status,
            notes: input.notes,
        },
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let q = resp.qr_code;
    Ok(AdminQrCode {
        id: q.id.to_string(),
        code: q.code,
        qr_hash: q.qr_hash,
        qr_type: q.qr_type,
        category: q.category,
        batch: q.batch,
        status: q.status,
        current_tab_id: q.current_tab_id.map(|id| id.to_string()),
        created_at: q.created_at.map(|d| d.to_rfc3339()),
        activated_at: q.activated_at.map(|d| d.to_rfc3339()),
    })
}

/// Delete a QR code (soft delete, only if inactive)
#[server]
pub async fn delete_qr_code(unit_id: String, qr_code_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::unit_repository,
        services::qr_code_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let unit_uuid = Uuid::parse_str(&unit_id)
        .map_err(|_| ServerFnError::new("Invalid unit ID"))?;
    let qr_uuid = Uuid::parse_str(&qr_code_id)
        .map_err(|_| ServerFnError::new("Invalid QR code ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(&pool, tenant_id, unit_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Unit not found"))?;

    qr_code_service::delete_qr_code(&pool, tenant_id, unit_uuid, qr_uuid, user_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}
