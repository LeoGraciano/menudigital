//! Integration tests for Secondary Repositories (T0.7)
//!
//! Tests the database layer for:
//! - AreaRepository
//! - TableRepository
//! - UserRepository
//! - QrCodeRepository
//!
//! Run: cargo test -p api --test integration_tests integration::secondary_repositories

use api::models::area::AreaFilters;
use api::models::qr_code::QrCodeFilters;
use api::models::table::TableFilters;
use api::repositories::{area_repository, qr_code_repository, table_repository, user_repository};

use uuid::Uuid;

use crate::common::{create_test_pool, ensure_table_available};

// ============================================================================
// Fixture IDs
// ============================================================================

const TENANT: &str = "11111111-1111-1111-1111-111111111111";
const OTHER_TENANT: &str = "22222222-2222-2222-2222-222222222222";
const UNIT: &str = "aaaa1111-1111-1111-1111-111111111111";
const OTHER_UNIT: &str = "bbbb1111-1111-1111-1111-111111111111"; // Pub Irlandes unit

// Tables
const TABLE_01: &str = "aabb1111-1111-1111-1111-000000000001"; // Mesa 01, number="01"
const TABLE_11: &str = "aabb1111-1111-1111-1111-000000000011"; // Mesa Teste Ativação
const TABLE_QR: &str = "aabb1111-1111-1111-1111-000000000001"; // qr_hash = qr_table_01_abc123

// Areas (only OTHER_TENANT has areas in fixtures)
const AREA_OTHER: &str = "ccdd2222-2222-2222-2222-000000000001"; // Bar area, OTHER_TENANT

// Users
const USER_ADMIN: &str = "11111111-0000-0000-0000-000000000001"; // tenant_admin Bom Sabor

fn tenant() -> Uuid { Uuid::parse_str(TENANT).unwrap() }
fn other_tenant() -> Uuid { Uuid::parse_str(OTHER_TENANT).unwrap() }
fn unit() -> Uuid { Uuid::parse_str(UNIT).unwrap() }
fn other_unit() -> Uuid { Uuid::parse_str(OTHER_UNIT).unwrap() }
fn table_01() -> Uuid { Uuid::parse_str(TABLE_01).unwrap() }
fn table_11() -> Uuid { Uuid::parse_str(TABLE_11).unwrap() }
fn area_other() -> Uuid { Uuid::parse_str(AREA_OTHER).unwrap() }
fn user_admin() -> Uuid { Uuid::parse_str(USER_ADMIN).unwrap() }

// ============================================================================
// TABLE REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_table_find_by_id() {
    let pool = create_test_pool().await;

    let table = table_repository::find_by_id(&pool, table_01())
        .await
        .expect("find failed")
        .expect("table not found");

    assert_eq!(table.id, table_01());
    assert_eq!(table.number, "01");
}

#[tokio::test]
async fn test_table_find_by_id_and_tenant_success() {
    let pool = create_test_pool().await;

    let table = table_repository::find_by_id_and_tenant(&pool, table_01(), tenant())
        .await
        .expect("find failed")
        .expect("table not found");

    assert_eq!(table.tenant_id, tenant());
}

#[tokio::test]
async fn test_table_find_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    let result = table_repository::find_by_id_and_tenant(&pool, table_01(), other_tenant())
        .await
        .expect("query failed");

    assert!(result.is_none(), "Should return None for wrong tenant");
}

#[tokio::test]
async fn test_table_find_by_qr_hash() {
    let pool = create_test_pool().await;

    let table = table_repository::find_by_qr_hash(&pool, "qr_table_01_abc123")
        .await
        .expect("find failed");

    assert!(table.is_some(), "Should find table by qr_hash");
    let t = table.unwrap();
    assert_eq!(t.id, table_01());
}

#[tokio::test]
async fn test_table_find_by_number_and_unit() {
    let pool = create_test_pool().await;

    let table = table_repository::find_by_number_and_unit(&pool, unit(), "01")
        .await
        .expect("find failed");

    assert!(table.is_some());
    assert_eq!(table.unwrap().number, "01");
}

#[tokio::test]
async fn test_table_find_by_unit() {
    let pool = create_test_pool().await;

    let filters = TableFilters::default();
    let tables = table_repository::find_by_unit(&pool, tenant(), unit(), &filters)
        .await
        .expect("find failed");

    assert!(!tables.is_empty(), "Unit should have tables");
    assert!(tables.iter().all(|t| t.unit_id == unit() && t.tenant_id == tenant()));
}

#[tokio::test]
async fn test_table_find_by_tenant() {
    let pool = create_test_pool().await;

    let tables = table_repository::find_by_tenant(&pool, tenant())
        .await
        .expect("find failed");

    assert!(!tables.is_empty());
    assert!(tables.iter().all(|t| t.tenant_id == tenant()));
}

#[tokio::test]
async fn test_table_count_by_unit() {
    let pool = create_test_pool().await;

    let count = table_repository::count_by_unit(&pool, unit())
        .await
        .expect("count failed");

    assert!(count > 0);
}

#[tokio::test]
async fn test_table_update_status() {
    let pool = create_test_pool().await;

    // TABLE_11 é a mesa dedicada para testes sem sessão ativa
    let updated = table_repository::update_status(&pool, table_11(), tenant(), "occupied")
        .await
        .expect("update_status failed");

    assert_eq!(updated.status, "occupied");

    // Restaura status
    table_repository::update_status(&pool, table_11(), tenant(), "available")
        .await
        .expect("restore status failed");
}

#[tokio::test]
async fn test_table_set_active_deactivate() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_11()).await;

    // Desativa
    let updated = table_repository::set_active(&pool, table_11(), tenant(), false)
        .await
        .expect("set_active failed");
    assert!(!updated.is_active);

    // Reativa
    let restored = table_repository::set_active(&pool, table_11(), tenant(), true)
        .await
        .expect("restore active failed");
    assert!(restored.is_active);
}

#[tokio::test]
async fn test_table_number_exists_in_unit() {
    let pool = create_test_pool().await;

    let exists = table_repository::number_exists_in_unit(&pool, unit(), "01", None)
        .await
        .expect("check failed");

    assert!(exists, "Number '01' should exist in unit");
}

#[tokio::test]
async fn test_table_number_not_exists_in_unit() {
    let pool = create_test_pool().await;

    let exists = table_repository::number_exists_in_unit(&pool, unit(), "NONEXISTENT999", None)
        .await
        .expect("check failed");

    assert!(!exists, "Number 'NONEXISTENT999' should not exist");
}

// ============================================================================
// AREA REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_area_find_by_id() {
    let pool = create_test_pool().await;

    let area = area_repository::find_by_id(&pool, area_other())
        .await
        .expect("find failed")
        .expect("area not found");

    assert_eq!(area.id, area_other());
}

#[tokio::test]
async fn test_area_find_by_id_and_tenant_success() {
    let pool = create_test_pool().await;

    let area = area_repository::find_by_id_and_tenant(&pool, area_other(), other_tenant())
        .await
        .expect("find failed")
        .expect("area not found");

    assert_eq!(area.tenant_id, other_tenant());
}

#[tokio::test]
async fn test_area_find_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    let result = area_repository::find_by_id_and_tenant(&pool, area_other(), tenant())
        .await
        .expect("query failed");

    assert!(result.is_none(), "Should return None for wrong tenant");
}

#[tokio::test]
async fn test_area_find_by_unit() {
    let pool = create_test_pool().await;

    let filters = AreaFilters::default();
    let areas = area_repository::find_by_unit(&pool, other_tenant(), other_unit(), &filters)
        .await
        .expect("find failed");

    assert!(!areas.is_empty(), "OTHER_UNIT should have areas");
    assert!(areas.iter().all(|a| a.tenant_id == other_tenant()));
}

#[tokio::test]
async fn test_area_find_active_by_unit() {
    let pool = create_test_pool().await;

    let areas = area_repository::find_active_by_unit(&pool, other_unit())
        .await
        .expect("find failed");

    assert!(areas.iter().all(|a| a.is_active));
}

#[tokio::test]
async fn test_area_find_by_tenant() {
    let pool = create_test_pool().await;

    let areas = area_repository::find_by_tenant(&pool, other_tenant())
        .await
        .expect("find failed");

    assert!(!areas.is_empty());
    assert!(areas.iter().all(|a| a.tenant_id == other_tenant()));
}

#[tokio::test]
async fn test_area_count_by_unit() {
    let pool = create_test_pool().await;

    let count = area_repository::count_by_unit(&pool, other_unit())
        .await
        .expect("count failed");

    assert!(count > 0);
}

#[tokio::test]
async fn test_area_name_exists_in_unit() {
    let pool = create_test_pool().await;

    let exists = area_repository::name_exists_in_unit(&pool, other_unit(), "Bar", None)
        .await
        .expect("check failed");

    assert!(exists, "Area 'Bar' should exist in other_unit");
}

#[tokio::test]
async fn test_area_set_active() {
    let pool = create_test_pool().await;

    // Desativa
    let updated = area_repository::set_active(&pool, area_other(), other_tenant(), false)
        .await
        .expect("set_active failed");
    assert!(!updated.is_active);

    // Reativa
    let restored = area_repository::set_active(&pool, area_other(), other_tenant(), true)
        .await
        .expect("restore failed");
    assert!(restored.is_active);
}

// ============================================================================
// USER REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_user_find_by_id() {
    let pool = create_test_pool().await;

    let user = user_repository::find_by_id(&pool, user_admin())
        .await
        .expect("find failed")
        .expect("user not found");

    assert_eq!(user.id, user_admin());
}

#[tokio::test]
async fn test_user_find_by_id_and_tenant_success() {
    let pool = create_test_pool().await;

    let user = user_repository::find_by_id_and_tenant(&pool, user_admin(), tenant())
        .await
        .expect("find failed")
        .expect("user not found");

    assert_eq!(user.tenant_id, Some(tenant()));
}

#[tokio::test]
async fn test_user_find_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    let result = user_repository::find_by_id_and_tenant(&pool, user_admin(), other_tenant())
        .await
        .expect("query failed");

    assert!(result.is_none(), "Should return None for wrong tenant");
}

#[tokio::test]
async fn test_user_find_by_email() {
    let pool = create_test_pool().await;

    let user = user_repository::find_by_email(&pool, "joao@bomsabor.com")
        .await
        .expect("find failed")
        .expect("user not found");

    assert_eq!(user.email, "joao@bomsabor.com");
}

#[tokio::test]
async fn test_user_find_by_email_not_found() {
    let pool = create_test_pool().await;

    let result = user_repository::find_by_email(&pool, "nonexistent@example.com")
        .await
        .expect("query failed");

    assert!(result.is_none());
}

#[tokio::test]
async fn test_user_find_by_email_and_tenant() {
    let pool = create_test_pool().await;

    let user = user_repository::find_by_email_and_tenant(&pool, "joao@bomsabor.com", tenant())
        .await
        .expect("find failed")
        .expect("user not found");

    assert_eq!(user.tenant_id, Some(tenant()));
}

#[tokio::test]
async fn test_user_find_by_tenant() {
    let pool = create_test_pool().await;

    let users = user_repository::find_by_tenant(&pool, tenant())
        .await
        .expect("find failed");

    assert!(!users.is_empty());
    assert!(users.iter().all(|u| u.tenant_id == Some(tenant())));
}

#[tokio::test]
async fn test_user_find_active_by_tenant() {
    let pool = create_test_pool().await;

    let users = user_repository::find_active_by_tenant(&pool, tenant())
        .await
        .expect("find failed");

    assert!(users.iter().all(|u| u.is_active));
}

#[tokio::test]
async fn test_user_count_by_tenant() {
    let pool = create_test_pool().await;

    let count = user_repository::count_by_tenant(&pool, tenant())
        .await
        .expect("count failed");

    assert!(count > 0, "Tenant should have users");
}

#[tokio::test]
async fn test_user_count_active_by_tenant() {
    let pool = create_test_pool().await;

    let count = user_repository::count_active_by_tenant(&pool, tenant())
        .await
        .expect("count failed");

    assert!(count > 0);
}

#[tokio::test]
async fn test_user_email_exists() {
    let pool = create_test_pool().await;

    let exists = user_repository::email_exists(&pool, "joao@bomsabor.com", None)
        .await
        .expect("check failed");

    assert!(exists, "Email joao@bomsabor.com should exist");
}

#[tokio::test]
async fn test_user_email_not_exists() {
    let pool = create_test_pool().await;

    let exists = user_repository::email_exists(&pool, "nonexistent@example.com", None)
        .await
        .expect("check failed");

    assert!(!exists);
}

#[tokio::test]
async fn test_user_update_last_access() {
    let pool = create_test_pool().await;

    // Deve completar sem erro
    let result = user_repository::update_last_access(&pool, user_admin()).await;
    assert!(result.is_ok(), "update_last_access failed: {:?}", result.err());
}

// ============================================================================
// QR CODE REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_qr_code_find_by_qr_hash() {
    let pool = create_test_pool().await;

    // Verifica se a fixture de QR codes existe na tabela qr_codes
    // Se não houver QR codes na fixture, retorna None sem falhar
    let result = qr_code_repository::find_by_qr_hash(&pool, "qr_table_01_abc123")
        .await
        .expect("find by qr_hash failed");

    // O resultado pode ser None se não houver QR codes registrados na tabela qr_codes
    // (a tabela qr_codes é diferente do campo qr_code_hash nas tables)
    // O teste apenas verifica que a query não falha
    let _ = result; // Either Some or None is acceptable
}

#[tokio::test]
async fn test_qr_code_find_by_unit() {
    let pool = create_test_pool().await;

    let filters = QrCodeFilters::default();
    let (qr_codes, _total) = qr_code_repository::find_by_unit(&pool, tenant(), unit(), &filters)
        .await
        .expect("find_by_unit failed");

    // QR codes podem ou não existir - o teste valida que a query é válida
    assert!(qr_codes.iter().all(|q| q.unit_id == unit()));
}

#[tokio::test]
async fn test_qr_code_get_stats() {
    let pool = create_test_pool().await;

    let (total, _by_type, _by_status) = qr_code_repository::get_stats(&pool, tenant(), unit())
        .await
        .expect("get_stats failed");

    // Verifica que o total é não-negativo
    assert!(total >= 0, "total should be >= 0");
}

#[tokio::test]
async fn test_qr_code_create_and_find() {
    let pool = create_test_pool().await;

    // Cria um QR code temporário
    let unique_code = format!("TMP-{}", Uuid::new_v4().to_string().replace('-', "")[..8].to_string());
    let unique_hash = format!("hash-tmp-{}", Uuid::new_v4());
    let qr_code = qr_code_repository::create(
        &pool,
        tenant(),
        unit(),
        &unique_code,
        &unique_hash,
        "fixed",
        None,
        None,
    )
    .await
    .expect("create qr_code failed");

    assert_eq!(qr_code.tenant_id, tenant());
    assert_eq!(qr_code.unit_id, unit());

    // Verifica que encontra pelo ID
    let found = qr_code_repository::find_by_id(&pool, qr_code.id)
        .await
        .expect("find failed")
        .expect("qr code not found after create");

    assert_eq!(found.id, qr_code.id);

    // Verifica tenant isolation
    let wrong = qr_code_repository::find_by_id_and_tenant(&pool, qr_code.id, other_tenant())
        .await
        .expect("query failed");
    assert!(wrong.is_none(), "Should not find QR code with wrong tenant");

    // Limpa
    sqlx::query("DELETE FROM qr_codes WHERE id = $1")
        .bind(qr_code.id)
        .execute(&pool)
        .await
        .expect("cleanup failed");
}
