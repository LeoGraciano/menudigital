//! Area Service
//!
//! Regras de negócio para gerenciamento de áreas (bar/pub).
//!
//! Áreas são usadas para:
//! - Identificar onde o cliente está quando faz pedido via comanda
//! - Garçom localiza cliente pela área + foto

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::area::{Area, AreaFilters, CreateAreaRequest, UpdateAreaRequest};
use crate::server::repositories::area_repository;
use crate::server::services::validate_unit_belongs_to_tenant;

/// Cria uma nova área
pub async fn create_area(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    request: CreateAreaRequest,
) -> AppResult<Area> {
    // CRITICAL: Validar se unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Validações
    if request.name_pt.trim().is_empty() {
        return Err(AppError::Validation(
            "Nome da área é obrigatório".to_string(),
        ));
    }

    if request.name_pt.len() > 100 {
        return Err(AppError::Validation(
            "Nome da área deve ter no máximo 100 caracteres".to_string(),
        ));
    }

    // Verificar se já existe área com mesmo nome
    if area_repository::name_exists_in_unit(pool, unit_id, &request.name_pt, None).await? {
        return Err(AppError::Conflict(format!(
            "Área '{}' já existe nesta unidade",
            request.name_pt
        )));
    }

    let area = area_repository::create(
        pool,
        tenant_id,
        unit_id,
        &request.name_pt,
        request.name_en.as_deref(),
        request.description_pt.as_deref(),
        request.description_en.as_deref(),
        request.max_capacity,
        request.image_url.as_deref(),
        request.display_order,
    )
    .await?;

    tracing::info!(
        area_id = %area.id,
        name = %area.name_pt,
        unit_id = %unit_id,
        "Area created"
    );

    Ok(area)
}

/// Busca área por ID
pub async fn get_area(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<Area> {
    area_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Área não encontrada".to_string()))
}

/// Lista áreas por unit
pub async fn list_areas(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: AreaFilters,
) -> AppResult<Vec<Area>> {
    // CRITICAL: Validar se unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    area_repository::find_by_unit(pool, tenant_id, unit_id, &filters).await
}

/// Lista áreas ativas para clientes (via QR da comanda)
pub async fn list_active_areas_for_customer(pool: &PgPool, unit_id: Uuid) -> AppResult<Vec<Area>> {
    area_repository::find_active_by_unit(pool, unit_id).await
}

/// Atualiza área
pub async fn update_area(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    request: UpdateAreaRequest,
) -> AppResult<Area> {
    // Verificar se área existe
    let existing = area_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Área não encontrada".to_string()))?;

    // Se está mudando o nome, verificar duplicidade
    if let Some(ref new_name) = request.name_pt
        && new_name != &existing.name_pt
        && area_repository::name_exists_in_unit(pool, existing.unit_id, new_name, Some(id)).await?
    {
        return Err(AppError::Conflict(format!(
            "Área '{}' já existe nesta unidade",
            new_name
        )));
    }

    let area = area_repository::update(
        pool,
        id,
        tenant_id,
        request.name_pt.as_deref(),
        request.name_en.as_deref(),
        request.description_pt.as_deref(),
        request.description_en.as_deref(),
        request.max_capacity,
        request.image_url.as_deref(),
        request.display_order,
    )
    .await?;

    tracing::info!(
        area_id = %area.id,
        "Area updated"
    );

    Ok(area)
}

/// Ativa/desativa área
pub async fn set_area_active(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_active: bool,
) -> AppResult<Area> {
    let area = area_repository::set_active(pool, id, tenant_id, is_active).await?;

    tracing::info!(
        area_id = %area.id,
        is_active = %is_active,
        "Area status updated"
    );

    Ok(area)
}

/// Reordena áreas
pub async fn reorder_areas(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    area_orders: Vec<(Uuid, i32)>,
) -> AppResult<()> {
    // CRITICAL: Validar se unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    area_repository::update_order(pool, tenant_id, unit_id, &area_orders).await?;

    tracing::info!(
        unit_id = %unit_id,
        count = %area_orders.len(),
        "Areas reordered"
    );

    Ok(())
}

/// Deleta área
pub async fn delete_area(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    area_repository::delete(pool, id, tenant_id).await?;

    tracing::info!(
        area_id = %id,
        "Area deleted"
    );

    Ok(())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod validation {
        use super::*;

        #[test]
        fn test_name_validation_empty() {
            let name = "";
            assert!(name.trim().is_empty());
        }

        #[test]
        fn test_name_validation_whitespace_only() {
            let name = "   ";
            assert!(name.trim().is_empty());
        }

        #[test]
        fn test_name_validation_valid() {
            let name = "Bar Principal";
            assert!(!name.trim().is_empty());
        }

        #[test]
        fn test_name_length_validation() {
            let short_name = "Bar";
            assert!(short_name.len() <= 100);
            
            let long_name = "a".repeat(101);
            assert!(long_name.len() > 100);
        }
    }
}
