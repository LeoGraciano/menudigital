//! QR Code Service
//!
//! Logica de negocio para QR Codes.
//!
//! Responsabilidades:
//! - Criar QR codes individuais e em lote
//! - Ativar/desativar QR codes
//! - Vincular/desvincular QR codes a clientes
//! - Gerenciar status (lost, damaged, retired)
//! - Registrar logs de uso
//! - Gerar estatisticas

use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::qr_code::{
    ActivateQrCodesRequest, ActivateQrCodesResponse, BindQrCodeRequest, BindQrCodeResponse,
    CreateQrCodeBatchRequest, CreateQrCodeBatchResponse, CreateQrCodeRequest, CreateQrCodeResponse,
    DeactivateQrCodesRequest, DeactivateQrCodesResponse, LookupQrCodeResponse, PaginationInfo,
    QrCodeFilters, QrCodeHistoryResponse, QrCodeResponse, QrCodeStats, QrCodeStatsResponse,
    QrCodeStatusCount, QrCodeType, QrCodesListResponse, UnbindQrCodeResponse,
    UpdateQrCodeStatusRequest, UpdateQrCodeStatusResponse,
};
use crate::server::models::tab::TabType;
use crate::server::repositories::{
    qr_code_repository, tab_repository::TabRepository, user_repository,
};
use crate::server::services::validate_unit_belongs_to_tenant;

// ============================================================================
// Helper Functions
// ============================================================================

/// Gera hash unico para QR code
fn generate_qr_hash(unit_id: Uuid, code: &str) -> String {
    let unique_id = Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let input = format!("qr:{}:{}:{}:{}", unit_id, code, unique_id, timestamp);

    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();

    // 32 caracteres hex
    hex::encode(&result[..16])
}

/// Valida tipo de QR code
fn validate_qr_type(qr_type: &str) -> AppResult<()> {
    if QrCodeType::from_str(qr_type).is_none() {
        return Err(AppError::Validation(format!(
            "Tipo invalido '{}'. Valores permitidos: fixed, session, dynamic",
            qr_type
        )));
    }
    Ok(())
}

// ============================================================================
// Create Operations
// ============================================================================

/// Cria um novo QR Code individual
pub async fn create_qr_code(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    request: CreateQrCodeRequest,
) -> AppResult<CreateQrCodeResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Validar codigo
    let code = request.code.trim();
    if code.is_empty() {
        return Err(AppError::Validation("Codigo e obrigatorio".to_string()));
    }

    // Validar tipo
    validate_qr_type(&request.qr_type)?;

    // Verificar se codigo ja existe
    if qr_code_repository::code_exists_in_unit(pool, unit_id, code).await? {
        return Err(AppError::Conflict(format!(
            "Codigo '{}' ja existe nesta unidade",
            code
        )));
    }

    // Gerar hash
    let qr_hash = generate_qr_hash(unit_id, code);

    // Criar QR code
    let qr_code = qr_code_repository::create(
        pool,
        tenant_id,
        unit_id,
        code,
        &qr_hash,
        &request.qr_type,
        request.category.as_deref(),
        request.batch.as_deref(),
    )
    .await?;

    Ok(CreateQrCodeResponse {
        message: "QR Code created successfully".to_string(),
        qr_code: QrCodeResponse::from(qr_code),
    })
}

/// Cria lote de QR Codes
pub async fn create_qr_code_batch(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    request: CreateQrCodeBatchRequest,
) -> AppResult<CreateQrCodeBatchResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Validar range
    request.validate_range().map_err(AppError::Validation)?;

    // Validar tipo
    validate_qr_type(&request.qr_type)?;

    // Gerar lista de codigos e hashes
    let mut codes: Vec<(String, String)> = Vec::new();

    for num in request.start_number..=request.end_number {
        let code = if request.prefix.is_empty() {
            num.to_string()
        } else {
            format!("{}{}", request.prefix, num)
        };

        // Verificar se codigo ja existe
        if qr_code_repository::code_exists_in_unit(pool, unit_id, &code).await? {
            return Err(AppError::Conflict(format!(
                "Codigo '{}' ja existe nesta unidade",
                code
            )));
        }

        let qr_hash = generate_qr_hash(unit_id, &code);
        codes.push((code, qr_hash));
    }

    // Criar em lote
    let qr_codes = qr_code_repository::create_batch(
        pool,
        tenant_id,
        unit_id,
        codes,
        &request.qr_type,
        request.category.as_deref(),
        request.batch.as_deref(),
    )
    .await?;

    let count = qr_codes.len();
    let responses: Vec<QrCodeResponse> = qr_codes.into_iter().map(QrCodeResponse::from).collect();

    Ok(CreateQrCodeBatchResponse {
        message: "Batch created successfully".to_string(),
        count,
        qr_codes: responses,
    })
}

// ============================================================================
// Read Operations
// ============================================================================

/// Lista QR Codes de uma unit
pub async fn list_qr_codes(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: QrCodeFilters,
) -> AppResult<QrCodesListResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let (qr_codes, total) =
        qr_code_repository::find_by_unit(pool, tenant_id, unit_id, &filters).await?;

    let responses: Vec<QrCodeResponse> = qr_codes.into_iter().map(QrCodeResponse::from).collect();

    Ok(QrCodesListResponse {
        qr_codes: responses,
        pagination: PaginationInfo {
            total,
            limit: filters.limit,
            offset: filters.offset,
        },
    })
}

/// Busca QR Code por ID
pub async fn get_qr_code(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    qr_code_id: Uuid,
) -> AppResult<QrCodeResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let qr_code = qr_code_repository::find_by_id_and_unit(pool, qr_code_id, tenant_id, unit_id)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    Ok(QrCodeResponse::from(qr_code))
}

/// Busca QR Code por hash (lookup ao escanear)
pub async fn lookup_qr_code(pool: &PgPool, qr_hash: &str) -> AppResult<LookupQrCodeResponse> {
    let qr_code = qr_code_repository::find_by_qr_hash(pool, qr_hash)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code invalido".to_string()))?;

    let message = match qr_code.status.as_str() {
        "ready" => "QR Code ready to bind".to_string(),
        "in_use" => "QR Code in use".to_string(),
        "inactive" => "QR Code not activated".to_string(),
        "lost" => "QR Code marked as lost".to_string(),
        "damaged" => "QR Code marked as damaged".to_string(),
        "retired" => "QR Code retired".to_string(),
        _ => "Unknown status".to_string(),
    };

    Ok(LookupQrCodeResponse {
        qr_code: QrCodeResponse::from(qr_code),
        message,
    })
}

/// Estatisticas de QR Codes
pub async fn get_qr_code_stats(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<QrCodeStatsResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let (total, by_status_vec, by_category_vec) =
        qr_code_repository::get_stats(pool, tenant_id, unit_id).await?;

    // Converter para struct
    let mut by_status = QrCodeStatusCount {
        inactive: 0,
        ready: 0,
        in_use: 0,
        lost: 0,
        damaged: 0,
        retired: 0,
    };

    for (status, count) in by_status_vec {
        match status.as_str() {
            "inactive" => by_status.inactive = count,
            "ready" => by_status.ready = count,
            "in_use" => by_status.in_use = count,
            "lost" => by_status.lost = count,
            "damaged" => by_status.damaged = count,
            "retired" => by_status.retired = count,
            _ => {}
        }
    }

    let by_category: std::collections::HashMap<String, i64> = by_category_vec.into_iter().collect();

    Ok(QrCodeStatsResponse {
        stats: QrCodeStats {
            total,
            by_status,
            by_category,
        },
    })
}

/// Historico de uso de um QR Code
pub async fn get_qr_code_history(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    qr_code_id: Uuid,
) -> AppResult<QrCodeHistoryResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let qr_code = qr_code_repository::find_by_id_and_unit(pool, qr_code_id, tenant_id, unit_id)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    let logs = qr_code_repository::find_usage_logs(pool, qr_code_id).await?;

    // Buscar nomes dos usuarios que performaram as acoes
    let mut history: Vec<crate::server::models::qr_code::QrCodeUsageLogResponse> =
        Vec::with_capacity(logs.len());

    for log in logs {
        // Buscar nome do usuário
        let user_name = user_repository::find_by_id(pool, log.performed_by)
            .await
            .ok()
            .flatten()
            .map(|u| u.name)
            .unwrap_or_else(|| "Usuário desconhecido".to_string());

        history.push(crate::server::models::qr_code::QrCodeUsageLogResponse {
            id: log.id,
            action: log.action,
            tab_id: log.tab_id,
            customer_document: log.customer_document,
            performed_by: crate::server::models::qr_code::PerformedByInfo {
                id: log.performed_by,
                name: user_name,
            },
            performed_at: log.performed_at,
            notes: log.notes,
        });
    }

    Ok(QrCodeHistoryResponse {
        qr_code: QrCodeResponse::from(qr_code),
        history,
    })
}

// ============================================================================
// Activation Operations
// ============================================================================

/// Ativa QR Codes
pub async fn activate_qr_codes(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    user_id: Uuid,
    request: ActivateQrCodesRequest,
) -> AppResult<ActivateQrCodesResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let activated_ids = match request {
        ActivateQrCodesRequest::ByIds(req) => {
            qr_code_repository::activate(pool, tenant_id, unit_id, &req.qr_code_ids).await?
        }
        ActivateQrCodesRequest::ByRange(req) => {
            qr_code_repository::activate_by_range(
                pool,
                tenant_id,
                unit_id,
                &req.range.start,
                &req.range.end,
            )
            .await?
        }
    };

    // Registrar logs
    for id in &activated_ids {
        qr_code_repository::create_usage_log(pool, *id, None, "activated", user_id, None, None)
            .await?;
    }

    let count = activated_ids.len();

    Ok(ActivateQrCodesResponse {
        message: "QR Codes activated successfully".to_string(),
        count,
        activated_ids,
    })
}

/// Desativa QR Codes
pub async fn deactivate_qr_codes(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    user_id: Uuid,
    request: DeactivateQrCodesRequest,
) -> AppResult<DeactivateQrCodesResponse> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let count = if request.all_ready {
        // Buscar todos ready para logar
        let ready_codes = qr_code_repository::find_all_ready(pool, tenant_id, unit_id).await?;

        for qr in &ready_codes {
            qr_code_repository::create_usage_log(
                pool,
                qr.id,
                None,
                "deactivated",
                user_id,
                None,
                None,
            )
            .await?;
        }

        qr_code_repository::deactivate_all_ready(pool, tenant_id, unit_id).await?
    } else if let Some(ids) = request.qr_code_ids {
        // Logar cada um
        for id in &ids {
            qr_code_repository::create_usage_log(
                pool,
                *id,
                None,
                "deactivated",
                user_id,
                None,
                None,
            )
            .await?;
        }

        qr_code_repository::deactivate(pool, tenant_id, unit_id, &ids).await?
    } else {
        return Err(AppError::Validation(
            "Informe qr_code_ids ou all_ready=true".to_string(),
        ));
    };

    Ok(DeactivateQrCodesResponse {
        message: "QR Codes deactivated successfully".to_string(),
        count,
    })
}

// ============================================================================
// Bind/Unbind Operations
// ============================================================================

/// Vincula QR Code a cliente (cria Tab)
pub async fn bind_qr_code(
    pool: &PgPool,
    tenant_id: Uuid,
    qr_code_id: Uuid,
    user_id: Uuid,
    request: BindQrCodeRequest,
) -> AppResult<BindQrCodeResponse> {
    // Buscar QR code
    let qr_code = qr_code_repository::find_by_id_and_tenant(pool, qr_code_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    // Validar se pode vincular
    if !qr_code.can_bind() {
        return Err(AppError::BadRequest(format!(
            "QR Code nao esta pronto para vincular. Status atual: {}",
            qr_code.status
        )));
    }

    // Gerar tab_number único
    let tab_number = format!("QR-{}", &qr_code.code[..8].to_uppercase());

    // Criar Tab real
    use crate::server::repositories::tab_repository::CreateTabParams;

    let tab = TabRepository::create(
        pool,
        CreateTabParams {
            tenant_id,
            unit_id: qr_code.unit_id,
            session_id: None, // QR codes são standalone
            tab_number,
            tab_type: TabType::Standalone,
            customer_name: request.customer_name.clone(),
            customer_phone: request.customer_phone.clone(),
            customer_document: request.customer_document.clone(),
            current_table_id: qr_code.table_id, // current_table_id do QR code
            current_area_id: None,              // QR codes não têm área associada
            minimum_consumption: request
                .minimum_consumption
                .unwrap_or(rust_decimal::Decimal::ZERO),
        },
    )
    .await?;

    let tab_id = tab.id;

    // Vincular
    let updated_qr = qr_code_repository::bind_to_tab(pool, qr_code_id, tenant_id, tab_id).await?;

    // Registrar log
    qr_code_repository::create_usage_log(
        pool,
        qr_code_id,
        Some(tab_id),
        "bound",
        user_id,
        request.customer_document.as_deref(),
        None,
    )
    .await?;

    Ok(BindQrCodeResponse {
        message: "QR Code bound successfully".to_string(),
        qr_code: QrCodeResponse::from(updated_qr),
    })
}

/// Desvincula QR Code de cliente
pub async fn unbind_qr_code(
    pool: &PgPool,
    tenant_id: Uuid,
    qr_code_id: Uuid,
    user_id: Uuid,
) -> AppResult<UnbindQrCodeResponse> {
    // Buscar QR code
    let qr_code = qr_code_repository::find_by_id_and_tenant(pool, qr_code_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    // Validar se pode desvincular
    if !qr_code.can_unbind() {
        return Err(AppError::BadRequest(format!(
            "QR Code nao esta em uso. Status atual: {}",
            qr_code.status
        )));
    }

    // Verificar se Tab está fechada antes de desvincular
    let tab_id = qr_code.current_tab_id;
    if let Some(tid) = tab_id
        && let Ok(Some(tab)) = TabRepository::find_by_id(pool, tid).await
    {
        // Permitir unbind apenas se tab está closed ou cancelled
        if tab.status != "closed" && tab.status != "cancelled" {
            return Err(AppError::BadRequest(format!(
                "Não é possível desvincular QR Code com comanda aberta. Status da comanda: {}",
                tab.status
            )));
        }
    }

    // Desvincular
    let updated_qr = qr_code_repository::unbind_from_tab(pool, qr_code_id, tenant_id).await?;

    // Registrar log
    qr_code_repository::create_usage_log(pool, qr_code_id, tab_id, "unbound", user_id, None, None)
        .await?;

    Ok(UnbindQrCodeResponse {
        message: "QR Code unbound successfully".to_string(),
        qr_code: QrCodeResponse::from(updated_qr),
    })
}

// ============================================================================
// Status Operations
// ============================================================================

/// Atualiza status do QR Code (lost, damaged, retired)
pub async fn update_qr_code_status(
    pool: &PgPool,
    tenant_id: Uuid,
    qr_code_id: Uuid,
    user_id: Uuid,
    request: UpdateQrCodeStatusRequest,
) -> AppResult<UpdateQrCodeStatusResponse> {
    // Validar status permitidos
    let allowed_statuses = ["lost", "damaged", "retired"];
    if !allowed_statuses.contains(&request.status.as_str()) {
        return Err(AppError::Validation(format!(
            "Status invalido '{}'. Valores permitidos: {:?}",
            request.status, allowed_statuses
        )));
    }

    // Buscar QR code
    let qr_code = qr_code_repository::find_by_id_and_tenant(pool, qr_code_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    // Nao permitir alterar se esta em uso
    if qr_code.is_in_use() {
        return Err(AppError::BadRequest(
            "Nao e possivel alterar status de QR Code em uso. Desvincule primeiro.".to_string(),
        ));
    }

    // Atualizar
    let updated_qr = qr_code_repository::update_status(
        pool,
        qr_code_id,
        tenant_id,
        &request.status,
        request.notes.as_deref(),
    )
    .await?;

    // Mapear acao para log
    let action = match request.status.as_str() {
        "lost" => "marked_lost",
        "damaged" => "marked_damaged",
        "retired" => "retired",
        _ => "updated",
    };

    // Registrar log
    qr_code_repository::create_usage_log(
        pool,
        qr_code_id,
        None,
        action,
        user_id,
        None,
        request.notes.as_deref(),
    )
    .await?;

    Ok(UpdateQrCodeStatusResponse {
        message: "QR Code status updated".to_string(),
        qr_code: QrCodeResponse::from(updated_qr),
    })
}

// ============================================================================
// Delete Operations (Soft Delete)
// ============================================================================

/// Soft delete de QR Code
/// QR Codes geram logs de uso, portanto usamos soft delete para manter historico
pub async fn delete_qr_code(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    qr_code_id: Uuid,
    user_id: Uuid,
) -> AppResult<()> {
    // Validar unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Verificar se existe e pertence a unit
    qr_code_repository::find_by_id_and_unit(pool, qr_code_id, tenant_id, unit_id)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    // Soft delete (registra log automaticamente)
    qr_code_repository::soft_delete(pool, qr_code_id, tenant_id, user_id).await?;

    Ok(())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    mod generate_qr_hash {
        use super::*;

        #[test]
        fn test_generate_qr_hash_produces_non_empty_string() {
            let unit_id = Uuid::new_v4();
            let code = "TEST001";
            let hash = generate_qr_hash(unit_id, code);
            assert!(!hash.is_empty());
        }

        #[test]
        fn test_generate_qr_hash_produces_32_char_hex() {
            let unit_id = Uuid::new_v4();
            let code = "TEST001";
            let hash = generate_qr_hash(unit_id, code);
            // Should be 32 hex characters (16 bytes)
            assert_eq!(hash.len(), 32);
            assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
        }

        #[test]
        fn test_generate_qr_hash_produces_unique_hashes() {
            let unit_id = Uuid::new_v4();
            let code = "TEST001";
            let hash1 = generate_qr_hash(unit_id, code);
            let hash2 = generate_qr_hash(unit_id, code);
            // Should be different (very high probability due to timestamp)
            assert_ne!(hash1, hash2);
        }

        #[test]
        fn test_generate_qr_hash_different_codes() {
            let unit_id = Uuid::new_v4();
            let hash1 = generate_qr_hash(unit_id, "CODE001");
            let hash2 = generate_qr_hash(unit_id, "CODE002");
            assert_ne!(hash1, hash2);
        }

        #[test]
        fn test_generate_qr_hash_different_units() {
            let unit_id1 = Uuid::new_v4();
            let unit_id2 = Uuid::new_v4();
            let hash1 = generate_qr_hash(unit_id1, "SAME");
            let hash2 = generate_qr_hash(unit_id2, "SAME");
            assert_ne!(hash1, hash2);
        }
    }

    mod validate_qr_type {
        use super::*;

        #[test]
        fn test_validate_qr_type_fixed() {
            let result = validate_qr_type("fixed");
            assert!(result.is_ok());
        }

        #[test]
        fn test_validate_qr_type_session() {
            let result = validate_qr_type("session");
            assert!(result.is_ok());
        }

        #[test]
        fn test_validate_qr_type_dynamic() {
            let result = validate_qr_type("dynamic");
            assert!(result.is_ok());
        }

        #[test]
        fn test_validate_qr_type_invalid() {
            let result = validate_qr_type("invalid");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("Tipo invalido"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_qr_type_empty() {
            let result = validate_qr_type("");
            assert!(result.is_err());
        }
    }
}
