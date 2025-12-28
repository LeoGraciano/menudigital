//! Validation Service
//!
//! Funcoes de validacao compartilhadas entre services.
//! Centraliza validacoes de seguranca multi-tenant.

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

/// Valida se unit pertence ao tenant (seguranca multi-tenant)
///
/// CRITICAL: Esta validacao DEVE ser chamada em TODA operacao que recebe
/// unit_id como parametro para garantir isolamento entre tenants.
pub async fn validate_unit_belongs_to_tenant(
    pool: &PgPool,
    unit_id: Uuid,
    tenant_id: Uuid,
) -> AppResult<()> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM units WHERE id = $1 AND tenant_id = $2")
            .bind(unit_id)
            .bind(tenant_id)
            .fetch_optional(pool)
            .await?;

    if exists.is_none() {
        return Err(AppError::Forbidden(
            "Unidade não pertence ao seu tenant".to_string(),
        ));
    }

    Ok(())
}
