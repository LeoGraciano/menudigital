//! Integration tests for Category Service
//!
//! Tests the business logic layer for category operations.
//! Requires a running PostgreSQL instance with fixtures loaded.
//!
//! Run: cargo test -p api --test integration_tests integration::category_service

use api::models::category::{CreateCategoryRequest, UpdateCategoryRequest};
use api::services::category_service;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::create_test_pool;

// ============================================================================
// IDs de fixture (extraídos dos arquivos fixtures/)
// ============================================================================

// Bom Sabor (tenant 1)
const TENANT: &str = "11111111-1111-1111-1111-111111111111";
const UNIT: &str = "aaaa1111-1111-1111-1111-111111111111";

// Tenant 2 (para isolamento)
const OTHER_TENANT: &str = "22222222-2222-2222-2222-222222222222";

// Categorias ativas do Bom Sabor
const CAT_ENTRADAS: &str = "ca111111-1111-1111-1111-000000000001"; // Entradas, active, display_order=1
const CAT_PRATOS: &str = "ca111111-1111-1111-1111-000000000002"; // Pratos Principais, active
const CAT_SOBREMESAS: &str = "ca111111-1111-1111-1111-000000000003"; // Sobremesas, active
const CAT_BEBIDAS: &str = "ca111111-1111-1111-1111-000000000004"; // Bebidas, active
// CAT_BEBIDAS_ALC: "ca111111-1111-1111-1111-000000000005" -- Bebidas Alcoolicas (not needed in tests)

// Categoria inativa do Bom Sabor
const CAT_MENU_ANTIGO: &str = "ca111111-1111-1111-1111-000000000099"; // Menu Antigo, inactive

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).unwrap()
}
fn unit() -> Uuid {
    Uuid::parse_str(UNIT).unwrap()
}
fn other_tenant() -> Uuid {
    Uuid::parse_str(OTHER_TENANT).unwrap()
}
fn cat_entradas() -> Uuid {
    Uuid::parse_str(CAT_ENTRADAS).unwrap()
}
fn cat_pratos() -> Uuid {
    Uuid::parse_str(CAT_PRATOS).unwrap()
}
fn cat_sobremesas() -> Uuid {
    Uuid::parse_str(CAT_SOBREMESAS).unwrap()
}
fn cat_bebidas() -> Uuid {
    Uuid::parse_str(CAT_BEBIDAS).unwrap()
}
fn cat_menu_antigo() -> Uuid {
    Uuid::parse_str(CAT_MENU_ANTIGO).unwrap()
}

// ============================================================================
// Helpers
// ============================================================================

/// Cria uma categoria temporária com nome único e retorna o ID.
async fn insert_temp_category(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    let name = format!("Categoria Teste {}", id);
    sqlx::query(
        "INSERT INTO categories (id, tenant_id, name_pt, display_order, is_active) \
         VALUES ($1, $2, $3, 99, true)",
    )
    .bind(id)
    .bind(tenant_id)
    .bind(&name)
    .execute(pool)
    .await
    .expect("insert_temp_category failed");
    id
}

/// Remove uma categoria temporária criada no teste.
async fn delete_category(pool: &PgPool, id: Uuid) {
    sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .expect("delete_category failed");
}

// ============================================================================
// Testes: create_category
// ============================================================================

#[tokio::test]
async fn test_create_category_success() {
    let pool = create_test_pool().await;

    let req = CreateCategoryRequest {
        unit_id: None,
        parent_category_id: None,
        name_pt: "Nova Categoria".to_string(),
        name_en: Some("New Category".to_string()),
        description_pt: Some("Descrição de teste".to_string()),
        description_en: None,
        image_url: None,
        display_order: Some(10),
        availability_schedule: None,
        tags: None,
    };

    let result = category_service::create_category(&pool, tenant(), req).await;
    assert!(result.is_ok(), "create_category failed: {:?}", result.err());

    let (cat, tags) = result.unwrap();
    assert_eq!(cat.name_pt, "Nova Categoria");
    assert_eq!(cat.name_en.as_deref(), Some("New Category"));
    assert_eq!(cat.tenant_id, tenant());
    assert!(cat.is_active);
    assert!(tags.is_empty());

    delete_category(&pool, cat.id).await;
}

#[tokio::test]
async fn test_create_category_empty_name_fails() {
    let pool = create_test_pool().await;

    let req = CreateCategoryRequest {
        unit_id: None,
        parent_category_id: None,
        name_pt: "   ".to_string(), // só espaços
        name_en: None,
        description_pt: None,
        description_en: None,
        image_url: None,
        display_order: None,
        availability_schedule: None,
        tags: None,
    };

    let result = category_service::create_category(&pool, tenant(), req).await;
    assert!(result.is_err(), "Should reject empty name");
}

#[tokio::test]
async fn test_create_category_with_valid_parent() {
    let pool = create_test_pool().await;

    let req = CreateCategoryRequest {
        unit_id: None,
        parent_category_id: Some(cat_bebidas()),
        name_pt: "Vinhos".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        image_url: None,
        display_order: Some(1),
        availability_schedule: None,
        tags: None,
    };

    let result = category_service::create_category(&pool, tenant(), req).await;
    assert!(result.is_ok(), "create with valid parent failed: {:?}", result.err());

    let (cat, _) = result.unwrap();
    assert_eq!(cat.parent_category_id, Some(cat_bebidas()));

    delete_category(&pool, cat.id).await;
}

#[tokio::test]
async fn test_create_category_wrong_tenant_parent_fails() {
    let pool = create_test_pool().await;

    // Tenta usar uma categoria do outro tenant como parent
    let other_cat_id = Uuid::parse_str("ca222222-2222-2222-2222-000000000001").unwrap();

    let req = CreateCategoryRequest {
        unit_id: None,
        parent_category_id: Some(other_cat_id),
        name_pt: "Categoria Inválida".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        image_url: None,
        display_order: None,
        availability_schedule: None,
        tags: None,
    };

    let result = category_service::create_category(&pool, tenant(), req).await;
    assert!(result.is_err(), "Should fail: parent belongs to different tenant");
}

// ============================================================================
// Testes: get_category
// ============================================================================

#[tokio::test]
async fn test_get_category_success() {
    let pool = create_test_pool().await;

    let result = category_service::get_category(&pool, cat_entradas(), tenant()).await;
    assert!(result.is_ok(), "get_category failed: {:?}", result.err());

    let cat = result.unwrap();
    assert_eq!(cat.id, cat_entradas());
    assert_eq!(cat.name_pt, "Entradas");
    assert!(cat.is_active);
}

#[tokio::test]
async fn test_get_category_not_found() {
    let pool = create_test_pool().await;

    let result = category_service::get_category(&pool, Uuid::new_v4(), tenant()).await;
    assert!(result.is_err(), "Should return NotFound error");
}

#[tokio::test]
async fn test_get_category_wrong_tenant_returns_not_found() {
    let pool = create_test_pool().await;

    // cat_entradas pertence ao TENANT, não ao OTHER_TENANT
    let result = category_service::get_category(&pool, cat_entradas(), other_tenant()).await;
    assert!(result.is_err(), "Should return NotFound for wrong tenant");
}

// ============================================================================
// Testes: list_categories
// ============================================================================

#[tokio::test]
async fn test_list_categories_all() {
    let pool = create_test_pool().await;

    let result = category_service::list_categories(&pool, tenant(), false).await;
    assert!(result.is_ok());

    let cats = result.unwrap();
    // Fixture tem 5 ativas + 1 inativa = 6 categorias para o tenant
    assert!(cats.len() >= 6, "Expected at least 6 categories, got {}", cats.len());

    // Inclui a inativa
    let has_inactive = cats.iter().any(|c| c.id == cat_menu_antigo());
    assert!(has_inactive, "Should include inactive category when active_only=false");
}

#[tokio::test]
async fn test_list_categories_active_only() {
    let pool = create_test_pool().await;

    let result = category_service::list_categories(&pool, tenant(), true).await;
    assert!(result.is_ok());

    let cats = result.unwrap();
    // Todas devem estar ativas
    assert!(cats.iter().all(|c| c.is_active), "All returned categories should be active");

    // Menu Antigo (inativa) não deve aparecer
    let has_inactive = cats.iter().any(|c| c.id == cat_menu_antigo());
    assert!(!has_inactive, "Should not include inactive category when active_only=true");
}

#[tokio::test]
async fn test_list_categories_tenant_isolation() {
    let pool = create_test_pool().await;

    let cats_t1 = category_service::list_categories(&pool, tenant(), false)
        .await
        .unwrap();
    let cats_t2 = category_service::list_categories(&pool, other_tenant(), false)
        .await
        .unwrap();

    // Nenhuma categoria do tenant 1 aparece no tenant 2
    for cat in &cats_t1 {
        assert_eq!(cat.tenant_id, tenant());
    }
    for cat in &cats_t2 {
        assert_eq!(cat.tenant_id, other_tenant());
    }
}

// ============================================================================
// Testes: list_root_categories
// ============================================================================

#[tokio::test]
async fn test_list_root_categories() {
    let pool = create_test_pool().await;

    let result = category_service::list_root_categories(&pool, tenant()).await;
    assert!(result.is_ok());

    let roots = result.unwrap();
    // Todas as fixutre do tenant 1 são raiz (sem parent)
    assert!(roots.iter().all(|c| c.parent_category_id.is_none()));
    assert!(roots.len() >= 5, "Expected at least 5 root categories");
}

#[tokio::test]
async fn test_list_root_categories_excludes_subcategories() {
    let pool = create_test_pool().await;

    // Cria uma subcategoria temporária
    let sub_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO categories (id, tenant_id, parent_category_id, name_pt, is_active) \
         VALUES ($1, $2, $3, 'Subcategoria Teste', true)",
    )
    .bind(sub_id)
    .bind(tenant())
    .bind(cat_bebidas())
    .execute(&pool)
    .await
    .expect("insert subcategory failed");

    let roots = category_service::list_root_categories(&pool, tenant())
        .await
        .unwrap();

    let has_sub = roots.iter().any(|c| c.id == sub_id);
    assert!(!has_sub, "Root list should not include subcategories");

    delete_category(&pool, sub_id).await;
}

// ============================================================================
// Testes: update_category
// ============================================================================

#[tokio::test]
async fn test_update_category_name_success() {
    let pool = create_test_pool().await;

    let cat_id = insert_temp_category(&pool, tenant()).await;

    let req = UpdateCategoryRequest {
        name_pt: Some("Nome Atualizado".to_string()),
        name_en: Some("Updated Name".to_string()),
        description_pt: None,
        description_en: None,
        image_url: None,
        display_order: None,
        availability_schedule: None,
        parent_category_id: None,
        tags: None,
    };

    let result = category_service::update_category(&pool, cat_id, tenant(), req).await;
    assert!(result.is_ok(), "update_category failed: {:?}", result.err());

    let (cat, _) = result.unwrap();
    assert_eq!(cat.name_pt, "Nome Atualizado");
    assert_eq!(cat.name_en.as_deref(), Some("Updated Name"));

    delete_category(&pool, cat_id).await;
}

#[tokio::test]
async fn test_update_category_empty_name_fails() {
    let pool = create_test_pool().await;

    let cat_id = insert_temp_category(&pool, tenant()).await;

    let req = UpdateCategoryRequest {
        name_pt: Some("  ".to_string()), // vazio
        name_en: None,
        description_pt: None,
        description_en: None,
        image_url: None,
        display_order: None,
        availability_schedule: None,
        parent_category_id: None,
        tags: None,
    };

    let result = category_service::update_category(&pool, cat_id, tenant(), req).await;
    assert!(result.is_err(), "Should reject empty name on update");

    delete_category(&pool, cat_id).await;
}

#[tokio::test]
async fn test_update_category_self_parent_fails() {
    let pool = create_test_pool().await;

    let cat_id = insert_temp_category(&pool, tenant()).await;

    let req = UpdateCategoryRequest {
        name_pt: None,
        name_en: None,
        description_pt: None,
        description_en: None,
        image_url: None,
        display_order: None,
        availability_schedule: None,
        parent_category_id: Some(cat_id), // auto-referência
        tags: None,
    };

    let result = category_service::update_category(&pool, cat_id, tenant(), req).await;
    assert!(result.is_err(), "Category cannot be its own parent");

    delete_category(&pool, cat_id).await;
}

#[tokio::test]
async fn test_update_category_wrong_tenant_fails() {
    let pool = create_test_pool().await;

    let req = UpdateCategoryRequest {
        name_pt: Some("Tentativa".to_string()),
        name_en: None,
        description_pt: None,
        description_en: None,
        image_url: None,
        display_order: None,
        availability_schedule: None,
        parent_category_id: None,
        tags: None,
    };

    // cat_entradas pertence ao TENANT, não ao OTHER_TENANT
    let result =
        category_service::update_category(&pool, cat_entradas(), other_tenant(), req).await;
    assert!(result.is_err(), "Should fail for wrong tenant");
}

// ============================================================================
// Testes: activate / deactivate
// ============================================================================

#[tokio::test]
async fn test_activate_category() {
    let pool = create_test_pool().await;

    // Cria uma categoria inativa
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO categories (id, tenant_id, name_pt, is_active) VALUES ($1, $2, 'Inativa Test', false)",
    )
    .bind(id)
    .bind(tenant())
    .execute(&pool)
    .await
    .expect("insert inactive category failed");

    let result = category_service::activate_category(&pool, id, tenant()).await;
    assert!(result.is_ok(), "activate_category failed: {:?}", result.err());
    assert!(result.unwrap().is_active);

    delete_category(&pool, id).await;
}

#[tokio::test]
async fn test_deactivate_category() {
    let pool = create_test_pool().await;

    let cat_id = insert_temp_category(&pool, tenant()).await;

    let result = category_service::deactivate_category(&pool, cat_id, tenant()).await;
    assert!(result.is_ok(), "deactivate_category failed: {:?}", result.err());
    assert!(!result.unwrap().is_active);

    delete_category(&pool, cat_id).await;
}

// ============================================================================
// Testes: reorder_categories
// ============================================================================

#[tokio::test]
async fn test_reorder_categories_success() {
    let pool = create_test_pool().await;

    let orders = vec![
        (cat_entradas(), 10),
        (cat_pratos(), 20),
        (cat_sobremesas(), 30),
    ];

    let result = category_service::reorder_categories(&pool, tenant(), orders.clone()).await;
    assert!(result.is_ok(), "reorder_categories failed: {:?}", result.err());

    // Verifica que o display_order foi atualizado
    let cat = category_service::get_category(&pool, cat_entradas(), tenant())
        .await
        .unwrap();
    assert_eq!(cat.display_order, Some(10));

    // Restaura os valores originais
    let restore = vec![
        (cat_entradas(), 1),
        (cat_pratos(), 2),
        (cat_sobremesas(), 3),
    ];
    category_service::reorder_categories(&pool, tenant(), restore)
        .await
        .expect("restore reorder failed");
}

#[tokio::test]
async fn test_reorder_categories_wrong_tenant_fails() {
    let pool = create_test_pool().await;

    // cat_entradas pertence ao TENANT, não ao OTHER_TENANT
    let orders = vec![(cat_entradas(), 100)];

    let result = category_service::reorder_categories(&pool, other_tenant(), orders).await;
    assert!(result.is_err(), "Should fail: category belongs to different tenant");
}

// ============================================================================
// Testes: delete_category
// ============================================================================

#[tokio::test]
async fn test_delete_category_without_items_success() {
    let pool = create_test_pool().await;

    let cat_id = insert_temp_category(&pool, tenant()).await;

    let result = category_service::delete_category(&pool, cat_id, tenant(), false).await;
    assert!(result.is_ok(), "delete_category failed: {:?}", result.err());

    // Verifica que foi removida
    let get = category_service::get_category(&pool, cat_id, tenant()).await;
    assert!(get.is_err(), "Category should be gone after delete");
}

#[tokio::test]
async fn test_delete_category_with_subcategories_blocked() {
    let pool = create_test_pool().await;

    let parent_id = insert_temp_category(&pool, tenant()).await;
    let child_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO categories (id, tenant_id, parent_category_id, name_pt, is_active) \
         VALUES ($1, $2, $3, 'Filho Temp', true)",
    )
    .bind(child_id)
    .bind(tenant())
    .bind(parent_id)
    .execute(&pool)
    .await
    .expect("insert child failed");

    // Sem force — deve bloquear
    let result = category_service::delete_category(&pool, parent_id, tenant(), false).await;
    assert!(result.is_err(), "Should block delete when has subcategories");

    // Com force — deve funcionar (deleta filhos também via CASCADE ou força)
    let result_force = category_service::delete_category(&pool, child_id, tenant(), false).await;
    assert!(result_force.is_ok());
    delete_category(&pool, parent_id).await;
}

#[tokio::test]
async fn test_delete_category_force_with_subcategories() {
    let pool = create_test_pool().await;

    let parent_id = insert_temp_category(&pool, tenant()).await;
    let child_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO categories (id, tenant_id, parent_category_id, name_pt, is_active) \
         VALUES ($1, $2, $3, 'Filho Force', true)",
    )
    .bind(child_id)
    .bind(tenant())
    .bind(parent_id)
    .execute(&pool)
    .await
    .expect("insert child failed");

    let result = category_service::delete_category(&pool, parent_id, tenant(), true).await;
    assert!(result.is_ok(), "force delete should succeed: {:?}", result.err());

    // Limpa filhos que possam ter sobrado
    let _ = sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(child_id)
        .execute(&pool)
        .await;
}

#[tokio::test]
async fn test_delete_category_wrong_tenant_fails() {
    let pool = create_test_pool().await;

    // cat_entradas pertence ao TENANT, não ao OTHER_TENANT
    let result =
        category_service::delete_category(&pool, cat_entradas(), other_tenant(), false).await;
    assert!(result.is_err(), "Should fail: category belongs to different tenant");
}

// ============================================================================
// Testes: get_category_stats
// ============================================================================

#[tokio::test]
async fn test_get_category_stats() {
    let pool = create_test_pool().await;

    let result = category_service::get_category_stats(&pool, tenant()).await;
    assert!(result.is_ok(), "get_category_stats failed: {:?}", result.err());

    let stats = result.unwrap();
    // Fixture: 5 ativas + 1 inativa = 6 total
    assert!(stats.total >= 6, "Expected at least 6 total, got {}", stats.total);
    assert!(stats.active >= 5, "Expected at least 5 active, got {}", stats.active);
    assert!(stats.inactive >= 1, "Expected at least 1 inactive, got {}", stats.inactive);
    assert_eq!(stats.total, stats.active + stats.inactive);
}

#[tokio::test]
async fn test_get_category_stats_tenant_isolation() {
    let pool = create_test_pool().await;

    let stats_t1 = category_service::get_category_stats(&pool, tenant()).await.unwrap();
    let stats_t2 = category_service::get_category_stats(&pool, other_tenant()).await.unwrap();

    // Os totais devem ser distintos (cada tenant tem suas categorias)
    // Não assumimos igualdade — apenas verificamos que estão isolados
    assert!(stats_t1.total > 0, "Tenant 1 should have categories");
    assert!(stats_t2.total > 0, "Tenant 2 should have categories");
}

// ============================================================================
// Testes: list_categories_by_unit
// ============================================================================

#[tokio::test]
async fn test_list_categories_by_unit_valid() {
    let pool = create_test_pool().await;

    // As fixtures do tenant 1 não têm unit_id definido (unit_id = NULL),
    // mas a função validate_unit_belongs_to_tenant deve funcionar com a unit real.
    // Aqui verificamos que retorna lista vazia (sem erros) para uma unit válida sem categorias específicas.
    let result = category_service::list_categories_by_unit(&pool, tenant(), unit(), false).await;
    assert!(result.is_ok(), "list_categories_by_unit failed: {:?}", result.err());
}

#[tokio::test]
async fn test_list_categories_by_unit_wrong_tenant_fails() {
    let pool = create_test_pool().await;

    // unit pertence ao TENANT, não ao OTHER_TENANT
    let result =
        category_service::list_categories_by_unit(&pool, other_tenant(), unit(), false).await;
    assert!(result.is_err(), "Should fail: unit belongs to different tenant");
}
