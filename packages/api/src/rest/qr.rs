//! REST QR Code Lookup — `/api/qr/*` (T5.3)
//!
//! Allows mobile clients to look up a QR code hash obtained from the camera
//! and resolve it to a table/tab record.

use axum::{Json, Router, extract::Path, http::HeaderMap, routing::get};

use crate::{
    db::get_pool,
    middleware::auth::extract_auth_from_bearer,
    models::qr_code::QrCode,
    repositories::qr_code_repository,
    shared::models::qr_code::QrLookupResponse,
};

use super::ApiError;

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new().route("/{hash}", get(lookup))
}

// ============================================================================
// Handler
// ============================================================================

/// Looks up a QR code by its hash.
///
/// The mobile client scans the physical QR code (which encodes the `qr_hash`
/// field from the database) and sends the raw scanned value in the URL path.
async fn lookup(
    headers: HeaderMap,
    Path(hash): Path<String>,
) -> Result<Json<QrLookupResponse>, ApiError> {
    // Auth required — only staff can resolve QR codes
    extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let qr: QrCode = qr_code_repository::find_by_qr_hash(pool, &hash)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("QR Code não encontrado"))?;

    let message = match qr.status.as_str() {
        "ready"    => "QR Code pronto para vincular",
        "in_use"   => "QR Code em uso",
        "inactive" => "QR Code não ativado",
        "lost"     => "QR Code marcado como perdido",
        "damaged"  => "QR Code marcado como danificado",
        "retired"  => "QR Code desativado",
        _          => "Status desconhecido",
    };

    Ok(Json(QrLookupResponse {
        id: qr.id.to_string(),
        code: qr.code,
        qr_type: qr.qr_type,
        status: qr.status,
        unit_id: qr.unit_id.to_string(),
        current_tab_id: qr.current_tab_id.map(|id| id.to_string()),
        message: message.to_string(),
    }))
}
