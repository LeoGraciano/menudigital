//! Area CRUD Integration Tests
//!
//! Testes de integração para o gerenciamento de áreas (bar/pub):
//! - Criar área com nome multi-idioma
//! - Listar áreas por unit com filtros
//! - Buscar área por ID
//! - Atualizar dados da área
//! - Ativar/desativar área
//! - Reordenar áreas
//! - Deletar área (apenas se não tiver histórico)
//!
//! Regras de Negócio:
//! - Nome em português é único por unit
//! - Áreas são ordenadas por display_order
//! - Usadas para localização do cliente em bar/pub

mod common;

use common::{cleanup_test_db, fixtures, load_fixtures, setup_test_db};
use uuid::Uuid;

// ============================================================================
// Repository Tests
// ============================================================================

mod repository_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_area_minimal() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO areas (tenant_id, unit_id, name_pt)
            VALUES ($1, $2, $3)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_PUB)
        .bind(fixtures::UNIT_PUB)
        .bind("Nova Área Teste")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create area with minimal data");
    }

    #[tokio::test]
    async fn test_create_area_full() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO areas (tenant_id, unit_id, name_pt, name_en, description_pt, description_en, max_capacity, display_order)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_PUB)
        .bind(fixtures::UNIT_PUB)
        .bind("Área Premium")
        .bind("Premium Area")
        .bind("Área exclusiva com serviço diferenciado")
        .bind("Exclusive area with premium service")
        .bind(25)
        .bind(10)
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create area with full data");
    }

    #[tokio::test]
    async fn test_find_area_by_id() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let area: Option<(String, Option<String>, Uuid)> =
            sqlx::query_as("SELECT name_pt, name_en, tenant_id FROM areas WHERE id = $1")
                .bind(fixtures::AREA_BAR)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(area.is_some(), "Area should exist");
        let (name_pt, name_en, tenant_id) = area.unwrap();
        assert_eq!(name_pt, "Bar");
        assert_eq!(name_en, Some("Bar".to_string()));
        assert_eq!(tenant_id, fixtures::TENANT_PUB);
    }

    #[tokio::test]
    async fn test_find_area_scoped_by_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to find pub area with restaurant tenant_id - should fail
        let area: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM areas WHERE id = $1 AND tenant_id = $2")
                .bind(fixtures::AREA_BAR)
                .bind(fixtures::TENANT_RESTAURANT) // Wrong tenant
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(area.is_none(), "Area should not be found with wrong tenant");

        // Find with correct tenant - should succeed
        let area: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM areas WHERE id = $1 AND tenant_id = $2")
                .bind(fixtures::AREA_BAR)
                .bind(fixtures::TENANT_PUB)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(area.is_some(), "Area should be found with correct tenant");
    }

    #[tokio::test]
    async fn test_list_areas_by_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let areas: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT id, name_pt FROM areas WHERE unit_id = $1 ORDER BY display_order",
        )
        .bind(fixtures::UNIT_PUB)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        assert!(areas.len() >= 4, "Should have at least 4 areas in pub unit");
    }

    #[tokio::test]
    async fn test_list_areas_ordered_by_display_order() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let areas: Vec<(String, i32)> = sqlx::query_as(
            "SELECT name_pt, COALESCE(display_order, 0) FROM areas WHERE unit_id = $1 ORDER BY display_order ASC, name_pt ASC",
        )
        .bind(fixtures::UNIT_PUB)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // Verify ordering
        for i in 1..areas.len() {
            assert!(
                areas[i].1 >= areas[i - 1].1,
                "Areas should be ordered by display_order"
            );
        }
    }

    #[tokio::test]
    async fn test_list_active_areas_only() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let areas: Vec<(Uuid,)> =
            sqlx::query_as("SELECT id FROM areas WHERE unit_id = $1 AND is_active = true")
                .bind(fixtures::UNIT_PUB)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        assert!(!areas.is_empty(), "Should have active areas");
    }

    #[tokio::test]
    async fn test_count_areas_by_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM areas WHERE unit_id = $1 AND is_active = true")
                .bind(fixtures::UNIT_PUB)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(count >= 4, "Should have at least 4 active areas");
    }

    #[tokio::test]
    async fn test_update_area() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Update area name and capacity
        sqlx::query(
            r#"
            UPDATE areas
            SET name_pt = $2, name_en = $3, max_capacity = $4, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(fixtures::AREA_VIP)
        .bind("Área VIP Premium")
        .bind("Premium VIP Area")
        .bind(50)
        .execute(&pool)
        .await
        .expect("Update should succeed");

        // Verify update
        let area: (String, Option<String>, Option<i32>) =
            sqlx::query_as("SELECT name_pt, name_en, max_capacity FROM areas WHERE id = $1")
                .bind(fixtures::AREA_VIP)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(area.0, "Área VIP Premium");
        assert_eq!(area.1, Some("Premium VIP Area".to_string()));
        assert_eq!(area.2, Some(50));
    }

    #[tokio::test]
    async fn test_deactivate_area() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Deactivate area
        sqlx::query("UPDATE areas SET is_active = false WHERE id = $1")
            .bind(fixtures::AREA_DANCE_FLOOR)
            .execute(&pool)
            .await
            .expect("Deactivate should succeed");

        // Verify
        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM areas WHERE id = $1")
            .bind(fixtures::AREA_DANCE_FLOOR)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(!is_active, "Area should be inactive");

        // Reactivate for other tests
        sqlx::query("UPDATE areas SET is_active = true WHERE id = $1")
            .bind(fixtures::AREA_DANCE_FLOOR)
            .execute(&pool)
            .await
            .expect("Reactivate should succeed");
    }

    #[tokio::test]
    async fn test_update_display_order() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Change display_order
        sqlx::query("UPDATE areas SET display_order = $2 WHERE id = $1")
            .bind(fixtures::AREA_VIP)
            .bind(1) // Move VIP to first position
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Verify order changed
        let (order,): (Option<i32>,) =
            sqlx::query_as("SELECT display_order FROM areas WHERE id = $1")
                .bind(fixtures::AREA_VIP)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(order, Some(1));

        // Reset for other tests
        sqlx::query("UPDATE areas SET display_order = 4 WHERE id = $1")
            .bind(fixtures::AREA_VIP)
            .execute(&pool)
            .await
            .expect("Reset should succeed");
    }
}

// ============================================================================
// Constraint Tests
// ============================================================================

mod constraint_tests {
    use super::*;

    #[tokio::test]
    async fn test_name_unique_per_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to create area with same name in same unit
        let result = sqlx::query(
            r#"
            INSERT INTO areas (tenant_id, unit_id, name_pt)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind(fixtures::TENANT_PUB)
        .bind(fixtures::UNIT_PUB)
        .bind("Bar") // Already exists
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with duplicate name in unit");

        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("areas_unit_id_name_pt_key"),
            "Error should mention unique constraint"
        );
    }

    #[tokio::test]
    async fn test_same_name_different_units_allowed() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Create tenant and two units
        let (tenant_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind("test-areas-tenant")
        .bind("Test Areas Tenant")
        .bind("pub")
        .bind("areas@test.com")
        .fetch_one(&pool)
        .await
        .expect("Insert tenant should succeed");

        let (unit1_id,): (Uuid,) =
            sqlx::query_as("INSERT INTO units (tenant_id, name) VALUES ($1, $2) RETURNING id")
                .bind(tenant_id)
                .bind("Unit 1")
                .fetch_one(&pool)
                .await
                .expect("Insert unit 1 should succeed");

        let (unit2_id,): (Uuid,) =
            sqlx::query_as("INSERT INTO units (tenant_id, name) VALUES ($1, $2) RETURNING id")
                .bind(tenant_id)
                .bind("Unit 2")
                .fetch_one(&pool)
                .await
                .expect("Insert unit 2 should succeed");

        // Create area "Bar" in unit 1
        sqlx::query("INSERT INTO areas (tenant_id, unit_id, name_pt) VALUES ($1, $2, $3)")
            .bind(tenant_id)
            .bind(unit1_id)
            .bind("Bar")
            .execute(&pool)
            .await
            .expect("Insert area in unit 1 should succeed");

        // Create area "Bar" in unit 2 - should work
        let result =
            sqlx::query("INSERT INTO areas (tenant_id, unit_id, name_pt) VALUES ($1, $2, $3)")
                .bind(tenant_id)
                .bind(unit2_id)
                .bind("Bar")
                .execute(&pool)
                .await;

        assert!(
            result.is_ok(),
            "Same name in different unit should be allowed"
        );
    }
}

// ============================================================================
// Multi-Language Tests
// ============================================================================

mod language_tests {
    use super::*;

    #[tokio::test]
    async fn test_area_with_both_languages() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let area: (String, Option<String>, Option<String>, Option<String>) = sqlx::query_as(
            "SELECT name_pt, name_en, description_pt, description_en FROM areas WHERE id = $1",
        )
        .bind(fixtures::AREA_MAIN_HALL)
        .fetch_one(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(area.0, "Salão Principal");
        assert_eq!(area.1, Some("Main Hall".to_string()));
    }

    #[tokio::test]
    async fn test_area_with_only_portuguese() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create area with only Portuguese
        let (id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO areas (tenant_id, unit_id, name_pt, description_pt)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_PUB)
        .bind(fixtures::UNIT_PUB)
        .bind("Área Exclusiva Brasil")
        .bind("Área apenas em português")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Verify English fields are null
        let area: (Option<String>, Option<String>) =
            sqlx::query_as("SELECT name_en, description_en FROM areas WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(area.0.is_none(), "name_en should be null");
        assert!(area.1.is_none(), "description_en should be null");
    }
}

// ============================================================================
// Cascade Tests
// ============================================================================

mod cascade_tests {
    use super::*;

    #[tokio::test]
    async fn test_areas_cascade_delete_with_unit() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Create tenant
        let (tenant_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind("cascade-area-test")
        .bind("Cascade Area Test")
        .bind("pub")
        .bind("cascade-area@test.com")
        .fetch_one(&pool)
        .await
        .expect("Insert tenant should succeed");

        // Create unit
        let (unit_id,): (Uuid,) =
            sqlx::query_as("INSERT INTO units (tenant_id, name) VALUES ($1, $2) RETURNING id")
                .bind(tenant_id)
                .bind("Test Unit")
                .fetch_one(&pool)
                .await
                .expect("Insert unit should succeed");

        // Create areas
        sqlx::query(
            r#"
            INSERT INTO areas (tenant_id, unit_id, name_pt)
            VALUES ($1, $2, 'Area 1'), ($1, $2, 'Area 2'), ($1, $2, 'Area 3')
            "#,
        )
        .bind(tenant_id)
        .bind(unit_id)
        .execute(&pool)
        .await
        .expect("Insert areas should succeed");

        // Verify areas exist
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM areas WHERE unit_id = $1")
            .bind(unit_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 3, "Should have 3 areas");

        // Delete unit (CASCADE should delete areas)
        sqlx::query("DELETE FROM units WHERE id = $1")
            .bind(unit_id)
            .execute(&pool)
            .await
            .expect("Delete unit should succeed");

        // Verify areas are deleted
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM areas WHERE unit_id = $1")
            .bind(unit_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 0, "Areas should be deleted with unit");
    }

    #[tokio::test]
    async fn test_areas_cascade_delete_with_tenant() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Create tenant
        let (tenant_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tenants (slug, name, business_type, contact_email)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind("cascade-tenant-area-test")
        .bind("Cascade Tenant Area Test")
        .bind("pub")
        .bind("cascade-tenant-area@test.com")
        .fetch_one(&pool)
        .await
        .expect("Insert tenant should succeed");

        // Create unit
        let (unit_id,): (Uuid,) =
            sqlx::query_as("INSERT INTO units (tenant_id, name) VALUES ($1, $2) RETURNING id")
                .bind(tenant_id)
                .bind("Test Unit")
                .fetch_one(&pool)
                .await
                .expect("Insert unit should succeed");

        // Create area
        sqlx::query("INSERT INTO areas (tenant_id, unit_id, name_pt) VALUES ($1, $2, 'Test Area')")
            .bind(tenant_id)
            .bind(unit_id)
            .execute(&pool)
            .await
            .expect("Insert area should succeed");

        // Delete tenant (CASCADE should delete unit -> areas)
        sqlx::query("DELETE FROM tenants WHERE id = $1")
            .bind(tenant_id)
            .execute(&pool)
            .await
            .expect("Delete tenant should succeed");

        // Verify areas are deleted
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM areas WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 0, "Areas should be deleted with tenant");
    }
}

// ============================================================================
// Business Logic Tests
// ============================================================================

mod business_logic_tests {
    use super::*;

    #[tokio::test]
    async fn test_delete_area_without_orders() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create a new area without any orders
        let (new_area_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO areas (tenant_id, unit_id, name_pt)
            VALUES ($1, $2, $3)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_PUB)
        .bind(fixtures::UNIT_PUB)
        .bind("Temp Area Delete Test")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Verify no orders reference this area
        let (order_count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM orders WHERE area_id = $1")
                .bind(new_area_id)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(order_count, 0, "New area should have no orders");

        // Delete should succeed
        let result = sqlx::query("DELETE FROM areas WHERE id = $1")
            .bind(new_area_id)
            .execute(&pool)
            .await;

        assert!(result.is_ok(), "Should delete area without orders");
    }

    #[tokio::test]
    async fn test_area_for_customer_location() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Simulate customer selecting area when making order
        // List active areas for customer to choose
        let areas: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(
            r#"
            SELECT id, name_pt, description_pt
            FROM areas
            WHERE unit_id = $1 AND is_active = true
            ORDER BY display_order ASC
            "#,
        )
        .bind(fixtures::UNIT_PUB)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        assert!(
            !areas.is_empty(),
            "Should have areas for customer to select"
        );

        // Verify each area has required fields
        for (id, name, _desc) in &areas {
            assert!(!id.is_nil(), "Area should have valid ID");
            assert!(!name.is_empty(), "Area should have name");
        }
    }

    #[tokio::test]
    async fn test_area_capacity_tracking() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Check areas with capacity defined
        let areas: Vec<(String, Option<i32>)> =
            sqlx::query_as("SELECT name_pt, max_capacity FROM areas WHERE unit_id = $1")
                .bind(fixtures::UNIT_PUB)
                .fetch_all(&pool)
                .await
                .expect("Query should succeed");

        // Some areas should have capacity defined
        let with_capacity: Vec<_> = areas.iter().filter(|(_, cap)| cap.is_some()).collect();
        assert!(
            !with_capacity.is_empty(),
            "Some areas should have capacity defined"
        );
    }
}

// ============================================================================
// Ordering Tests
// ============================================================================

mod ordering_tests {
    use super::*;

    #[tokio::test]
    async fn test_reorder_areas() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Use known fixture areas: AREA_BAR (order 1) and AREA_MAIN_HALL (order 2)
        let bar_id = fixtures::AREA_BAR;
        let main_hall_id = fixtures::AREA_MAIN_HALL;

        // Set AREA_MAIN_HALL to order -1 (before AREA_BAR which has order 1)
        sqlx::query("UPDATE areas SET display_order = $2 WHERE id = $1")
            .bind(main_hall_id)
            .bind(-1)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Verify new order - MAIN_HALL should now be first
        let after: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM areas WHERE unit_id = $1 ORDER BY display_order LIMIT 1",
        )
        .bind(fixtures::UNIT_PUB)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(
            after[0].0, main_hall_id,
            "Main hall should now be first after reorder"
        );

        // Restore original order for other tests
        sqlx::query("UPDATE areas SET display_order = $2 WHERE id = $1")
            .bind(main_hall_id)
            .bind(2)
            .execute(&pool)
            .await
            .expect("Restore should succeed");
    }

    #[tokio::test]
    async fn test_default_display_order() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create area without specifying display_order
        let (id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO areas (tenant_id, unit_id, name_pt)
            VALUES ($1, $2, $3)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_PUB)
        .bind(fixtures::UNIT_PUB)
        .bind("Area Without Order")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Verify default order is 0
        let (order,): (Option<i32>,) =
            sqlx::query_as("SELECT display_order FROM areas WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(order, Some(0), "Default display_order should be 0");

        // Cleanup
        sqlx::query("DELETE FROM areas WHERE id = $1")
            .bind(id)
            .execute(&pool)
            .await
            .ok();
    }
}
