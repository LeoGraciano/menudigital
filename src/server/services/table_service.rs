//! Table Service
//!
//! Lógica de negócio para mesas.
//!
//! Responsabilidades:
//! - Criar mesa com QR code hash único
//! - Validar número único por unit
//! - Gerenciar status da mesa
//! - Regenerar QR code (invalida sessões)

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::events::{DomainEvent, EventDispatcher};
use crate::server::models::table::{
    CreateTableRequest, Table, TableFilters, TableResponse, TablesListResponse, UpdateTableRequest,
};
use crate::server::repositories::table_repository;
use crate::server::services::validate_unit_belongs_to_tenant;

/// Gera hash único para QR code
fn generate_qr_hash() -> String {
    use sha2::{Digest, Sha256};

    let unique_id = Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let input = format!("table:{}:{}", unique_id, timestamp);

    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();

    // 32 caracteres hex
    hex::encode(&result[..16])
}

/// Cria uma nova mesa
pub async fn create_table(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    request: CreateTableRequest,
) -> AppResult<TableResponse> {
    // CRITICAL: Validar se unit pertence ao tenant (segurança multi-tenant)
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Validar número
    if request.number.trim().is_empty() {
        return Err(AppError::Validation(
            "Número da mesa é obrigatório".to_string(),
        ));
    }

    // Verificar se número já existe na unit
    if table_repository::number_exists_in_unit(pool, unit_id, &request.number, None).await? {
        return Err(AppError::Conflict(format!(
            "Mesa '{}' já existe nesta unidade",
            request.number
        )));
    }

    // Gerar QR code hash único
    let qr_hash = generate_qr_hash();

    // Criar mesa
    let table = table_repository::create(
        pool,
        tenant_id,
        unit_id,
        &request.number,
        request.display_name.as_deref(),
        request.capacity,
        request.location.as_deref(),
        &qr_hash,
    )
    .await?;

    // Disparar evento TableCreated
    EventDispatcher::dispatch(DomainEvent::TableCreated {
        table_id: table.id,
        unit_id: table.unit_id,
        tenant_id: table.tenant_id,
        table_number: table.number.clone(),
    })
    .await;

    Ok(TableResponse::from(table))
}

/// Busca mesa por ID
pub async fn get_table(pool: &PgPool, tenant_id: Uuid, table_id: Uuid) -> AppResult<TableResponse> {
    let table = table_repository::find_by_id_and_tenant(pool, table_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    Ok(TableResponse::from(table))
}

/// Lista mesas de uma unit
pub async fn list_tables(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: TableFilters,
) -> AppResult<TablesListResponse> {
    // CRITICAL: Validar se unit pertence ao tenant (segurança multi-tenant)
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    let tables = table_repository::find_by_unit(pool, tenant_id, unit_id, &filters).await?;

    let total = tables.len() as i64;
    let table_responses: Vec<TableResponse> = tables.into_iter().map(TableResponse::from).collect();

    Ok(TablesListResponse {
        tables: table_responses,
        total,
    })
}

/// Atualiza mesa
pub async fn update_table(
    pool: &PgPool,
    tenant_id: Uuid,
    table_id: Uuid,
    request: UpdateTableRequest,
) -> AppResult<TableResponse> {
    // Verificar se número já existe (se estiver alterando)
    if let Some(ref number) = request.number {
        let existing = table_repository::find_by_id_and_tenant(pool, table_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

        if table_repository::number_exists_in_unit(pool, existing.unit_id, number, Some(table_id))
            .await?
        {
            return Err(AppError::Conflict(format!(
                "Mesa '{}' já existe nesta unidade",
                number
            )));
        }
    }

    let table = table_repository::update(
        pool,
        table_id,
        tenant_id,
        request.number.as_deref(),
        request.display_name.as_deref(),
        request.capacity,
        request.location.as_deref(),
    )
    .await?;

    Ok(TableResponse::from(table))
}

/// Atualiza status da mesa
pub async fn update_table_status(
    pool: &PgPool,
    tenant_id: Uuid,
    table_id: Uuid,
    new_status: &str,
) -> AppResult<TableResponse> {
    // Validar status
    let valid_statuses = ["available", "occupied", "reserved", "inactive"];
    if !valid_statuses.contains(&new_status) {
        return Err(AppError::Validation(format!(
            "Status inválido. Valores permitidos: {:?}",
            valid_statuses
        )));
    }

    // Buscar mesa atual para evento
    let current = table_repository::find_by_id_and_tenant(pool, table_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    let old_status = current.status.clone();

    // Atualizar status
    let table = table_repository::update_status(pool, table_id, tenant_id, new_status).await?;

    // Disparar evento TableStatusChanged
    EventDispatcher::dispatch(DomainEvent::TableStatusChanged {
        table_id: table.id,
        unit_id: table.unit_id,
        tenant_id: table.tenant_id,
        old_status,
        new_status: new_status.to_string(),
    })
    .await;

    Ok(TableResponse::from(table))
}

/// Ativa mesa
pub async fn activate_table(
    pool: &PgPool,
    tenant_id: Uuid,
    table_id: Uuid,
) -> AppResult<TableResponse> {
    let table = table_repository::set_active(pool, table_id, tenant_id, true).await?;
    Ok(TableResponse::from(table))
}

/// Desativa mesa
pub async fn deactivate_table(
    pool: &PgPool,
    tenant_id: Uuid,
    table_id: Uuid,
) -> AppResult<TableResponse> {
    let table = table_repository::set_active(pool, table_id, tenant_id, false).await?;
    Ok(TableResponse::from(table))
}

/// Regenera QR code da mesa
/// ATENÇÃO: Invalida sessões ativas!
pub async fn regenerate_qr_code(
    pool: &PgPool,
    tenant_id: Uuid,
    table_id: Uuid,
) -> AppResult<TableResponse> {
    // Buscar mesa atual para evento
    let current = table_repository::find_by_id_and_tenant(pool, table_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    let old_hash = current.qr_code_hash.clone();
    let new_hash = generate_qr_hash();

    // Regenerar hash
    let table = table_repository::regenerate_qr_hash(pool, table_id, tenant_id, &new_hash).await?;

    // Disparar evento QrCodeRegenerated
    // Nota: O handler deste evento pode fechar sessões ativas se necessário
    EventDispatcher::dispatch(DomainEvent::QrCodeRegenerated {
        table_id: table.id,
        unit_id: table.unit_id,
        tenant_id: table.tenant_id,
        old_hash,
        new_hash,
    })
    .await;

    Ok(TableResponse::from(table))
}

/// Deleta mesa (apenas se não tiver histórico)
pub async fn delete_table(pool: &PgPool, tenant_id: Uuid, table_id: Uuid) -> AppResult<()> {
    table_repository::delete(pool, table_id, tenant_id).await
}

/// Busca mesa por QR hash (acesso público)
pub async fn get_table_by_qr_hash(pool: &PgPool, qr_hash: &str) -> AppResult<Table> {
    let table = table_repository::find_by_qr_hash(pool, qr_hash)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code inválido".to_string()))?;

    Ok(table)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod generate_qr_hash {
        use super::*;

        #[test]
        fn test_generate_qr_hash_produces_non_empty_string() {
            let hash = generate_qr_hash();
            assert!(!hash.is_empty());
        }

        #[test]
        fn test_generate_qr_hash_produces_32_char_hex() {
            let hash = generate_qr_hash();
            // Should be 32 hex characters (16 bytes)
            assert_eq!(hash.len(), 32);
            assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
        }

        #[test]
        fn test_generate_qr_hash_produces_unique_hashes() {
            let hash1 = generate_qr_hash();
            let hash2 = generate_qr_hash();
            // Should be different (very high probability)
            assert_ne!(hash1, hash2);
        }

        #[test]
        fn test_generate_qr_hash_format() {
            let hash = generate_qr_hash();
            // Should be lowercase hex
            assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }
}
