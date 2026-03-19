//! Validation Service
//!
//! Funcoes de validacao compartilhadas entre services.
//! Centraliza validacoes de seguranca multi-tenant.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};

/// Valida se unit pertence ao tenant E está ativa (seguranca multi-tenant)
///
/// CRITICAL: Esta validacao DEVE ser chamada em TODA operacao que recebe
/// unit_id como parametro para garantir isolamento entre tenants.
/// Retorna 404 se a unidade não existe, não pertence ao tenant ou está inativa.
pub async fn validate_unit_belongs_to_tenant(
    pool: &PgPool,
    unit_id: Uuid,
    tenant_id: Uuid,
) -> AppResult<()> {
    let result: Option<(Uuid, bool)> =
        sqlx::query_as("SELECT id, is_active FROM units WHERE id = $1 AND tenant_id = $2")
            .bind(unit_id)
            .bind(tenant_id)
            .fetch_optional(pool)
            .await?;

    match result {
        None => {
            return Err(AppError::NotFound("Unit not found".to_string()));
        }
        Some((_, is_active)) if !is_active => {
            return Err(AppError::NotFound("Unit not found".to_string()));
        }
        _ => {}
    }

    Ok(())
}
