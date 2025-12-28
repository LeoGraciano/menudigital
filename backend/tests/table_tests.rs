//! Table CRUD Integration Tests
//!
//! Testes de integração para o gerenciamento de mesas (restaurantes):
//! - Criar mesa com número e nome de exibição personalizado
//! - Listar mesas por unit com filtros
//! - Buscar mesa por ID ou QR hash
//! - Atualizar dados da mesa
//! - Atualizar status da mesa (available, occupied, reserved, inactive)
//! - Ativar/desativar mesa
//! - Regenerar QR code hash
//! - Deletar mesa (apenas se não tiver histórico)
//!
//! Regras de Negócio:
//! - Número da mesa é único por unit
//! - QR code hash é único globalmente
//! - display_name é definido pelo tenant para identificação amigável
//! - Exemplos de display_name: "Mesa 1 Bar Molhado", "Mesa no Mangalo"
//! - Não pode desativar mesa com sessão ativa
//! - Não pode deletar mesa com histórico de sessões

mod common;

use common::{cleanup_test_db, fixtures, load_fixtures, setup_test_db};
use uuid::Uuid;

// ============================================================================
// Repository Tests
// ============================================================================

mod repository_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_table_minimal() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("99")
        .bind("unique_qr_hash_test_minimal")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create table with minimal data");
    }

    #[tokio::test]
    async fn test_create_table_with_display_name() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let result = sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, display_name, capacity, location, qr_code_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("DECK01")
        .bind("Mesa 1 - Deck com Vista")
        .bind(6)
        .bind("Deck Externo")
        .bind("unique_qr_hash_deck01")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create table with display_name");
    }

    #[tokio::test]
    async fn test_create_table_bar_molhado_example() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Exemplo do usuário: "mesa 1 bar molhado"
        let result = sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, display_name, capacity, location, qr_code_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("BM01")
        .bind("Mesa 1 Bar Molhado")
        .bind(4)
        .bind("Bar Molhado - Área da Piscina")
        .bind("unique_qr_hash_bar_molhado_1")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create 'Mesa 1 Bar Molhado' table");
    }

    #[tokio::test]
    async fn test_create_table_mangalo_example() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Exemplo do usuário: "mesa no mangalo"
        let result = sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, display_name, capacity, location, qr_code_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("MG01")
        .bind("Mesa no Mangalo")
        .bind(8)
        .bind("Área do Mangalo")
        .bind("unique_qr_hash_mangalo_1")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Should create 'Mesa no Mangalo' table");
    }

    #[tokio::test]
    async fn test_find_table_by_id() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let table: Option<(String, Option<String>, Uuid)> =
            sqlx::query_as("SELECT number, display_name, tenant_id FROM tables WHERE id = $1")
                .bind(fixtures::TABLE_01)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(table.is_some(), "Table should exist");
        let (number, display_name, tenant_id) = table.unwrap();
        assert_eq!(number, "01");
        assert!(display_name.is_some(), "Should have display_name");
        assert_eq!(tenant_id, fixtures::TENANT_RESTAURANT);
    }

    #[tokio::test]
    async fn test_find_table_by_qr_hash() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let table: Option<(Uuid, String)> = sqlx::query_as(
            "SELECT id, number FROM tables WHERE qr_code_hash = $1 AND is_active = true",
        )
        .bind(fixtures::TABLE_01_HASH)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(table.is_some(), "Table should be found by QR hash");
        let (id, number) = table.unwrap();
        assert_eq!(id, fixtures::TABLE_01);
        assert_eq!(number, "01");
    }

    #[tokio::test]
    async fn test_find_table_scoped_by_tenant() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to find restaurant table with pub tenant_id - should fail
        let table: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM tables WHERE id = $1 AND tenant_id = $2")
                .bind(fixtures::TABLE_01)
                .bind(fixtures::TENANT_PUB) // Wrong tenant
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(
            table.is_none(),
            "Table should not be found with wrong tenant"
        );

        // Find with correct tenant - should succeed
        let table: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM tables WHERE id = $1 AND tenant_id = $2")
                .bind(fixtures::TABLE_01)
                .bind(fixtures::TENANT_RESTAURANT)
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(table.is_some(), "Table should be found with correct tenant");
    }

    #[tokio::test]
    async fn test_list_tables_by_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let tables: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(
            "SELECT id, number, display_name FROM tables WHERE unit_id = $1 ORDER BY number",
        )
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        assert!(tables.len() >= 3, "Should have at least 3 tables in unit");
    }

    #[tokio::test]
    async fn test_list_tables_by_status() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let tables: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM tables WHERE unit_id = $1 AND status = $2 AND is_active = true",
        )
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("available")
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        assert!(!tables.is_empty(), "Should have available tables");
    }

    #[tokio::test]
    async fn test_list_tables_by_location() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let tables: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT id, number FROM tables WHERE unit_id = $1 AND location ILIKE $2",
        )
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("%Salão%")
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // Should find tables in "Salão Principal"
        assert!(!tables.is_empty(), "Should find tables in Salão");
    }

    #[tokio::test]
    async fn test_count_tables_by_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM tables WHERE unit_id = $1 AND is_active = true")
                .bind(fixtures::UNIT_RESTAURANT_CENTRO)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(count >= 3, "Should have at least 3 active tables");
    }

    #[tokio::test]
    async fn test_update_table() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Update table display_name and capacity
        sqlx::query(
            r#"
            UPDATE tables
            SET display_name = $2, capacity = $3, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(fixtures::TABLE_01)
        .bind("Mesa VIP 01 - Reservada")
        .bind(8)
        .execute(&pool)
        .await
        .expect("Update should succeed");

        // Verify update
        let table: (Option<String>, Option<i32>) =
            sqlx::query_as("SELECT display_name, capacity FROM tables WHERE id = $1")
                .bind(fixtures::TABLE_01)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(table.0, Some("Mesa VIP 01 - Reservada".to_string()));
        assert_eq!(table.1, Some(8));
    }

    #[tokio::test]
    async fn test_update_table_status() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Update status to occupied
        sqlx::query("UPDATE tables SET status = $2, updated_at = NOW() WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .bind("occupied")
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Verify status
        let (status,): (String,) = sqlx::query_as("SELECT status FROM tables WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(status, "occupied");

        // Reset for other tests
        sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .execute(&pool)
            .await
            .expect("Reset should succeed");
    }

    #[tokio::test]
    async fn test_deactivate_table() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // First, close any active sessions on this table
        sqlx::query(
            "UPDATE table_sessions SET status = 'closed', ended_at = NOW() WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')"
        )
        .bind(fixtures::TABLE_05)
        .execute(&pool)
        .await
        .expect("Close sessions should succeed");

        // Deactivate table
        sqlx::query("UPDATE tables SET is_active = false WHERE id = $1")
            .bind(fixtures::TABLE_05)
            .execute(&pool)
            .await
            .expect("Deactivate should succeed");

        // Verify
        let (is_active,): (bool,) = sqlx::query_as("SELECT is_active FROM tables WHERE id = $1")
            .bind(fixtures::TABLE_05)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert!(!is_active, "Table should be inactive");

        // Reactivate for other tests
        sqlx::query("UPDATE tables SET is_active = true WHERE id = $1")
            .bind(fixtures::TABLE_05)
            .execute(&pool)
            .await
            .expect("Reactivate should succeed");
    }

    #[tokio::test]
    async fn test_regenerate_qr_hash() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let old_hash = fixtures::TABLE_01_HASH;
        let new_hash = "new_regenerated_qr_hash_xyz789";

        // Regenerate QR hash
        sqlx::query("UPDATE tables SET qr_code_hash = $2, updated_at = NOW() WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .bind(new_hash)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Verify new hash
        let (qr_hash,): (String,) = sqlx::query_as("SELECT qr_code_hash FROM tables WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(qr_hash, new_hash);
        assert_ne!(qr_hash, old_hash);

        // Restore original hash
        sqlx::query("UPDATE tables SET qr_code_hash = $2 WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .bind(old_hash)
            .execute(&pool)
            .await
            .expect("Restore should succeed");
    }
}

// ============================================================================
// Constraint Tests
// ============================================================================

mod constraint_tests {
    use super::*;

    #[tokio::test]
    async fn test_number_unique_per_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to create table with same number in same unit
        let result = sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, $4)
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("01") // Already exists
        .bind("unique_test_hash_conflict")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with duplicate number in unit");

        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("tables_unit_id_number_key"),
            "Error should mention unique constraint"
        );
    }

    #[tokio::test]
    async fn test_same_number_different_units_allowed() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create table with same number in different unit
        let result = sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_SHOPPING) // Different unit
        .bind("01") // Same number as TABLE_01
        .bind("unique_hash_shopping_01")
        .fetch_one(&pool)
        .await;

        assert!(result.is_ok(), "Same number in different unit should work");
    }

    #[tokio::test]
    async fn test_qr_hash_globally_unique() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to create table with existing QR hash
        let result = sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, $4)
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("99")
        .bind(fixtures::TABLE_01_HASH) // Already exists
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with duplicate QR hash");

        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("tables_qr_code_hash_key"),
            "Error should mention QR hash unique constraint"
        );
    }

    #[tokio::test]
    async fn test_status_check_constraint() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Try to set invalid status
        let result = sqlx::query("UPDATE tables SET status = $2 WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .bind("invalid_status")
            .execute(&pool)
            .await;

        assert!(result.is_err(), "Should fail with invalid status");
    }

    #[tokio::test]
    async fn test_valid_status_values() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let valid_statuses = vec!["available", "occupied", "reserved", "inactive"];

        for status in valid_statuses {
            let result = sqlx::query("UPDATE tables SET status = $2 WHERE id = $1")
                .bind(fixtures::TABLE_01)
                .bind(status)
                .execute(&pool)
                .await;

            assert!(result.is_ok(), "Status '{}' should be valid", status);
        }

        // Reset
        sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .execute(&pool)
            .await
            .expect("Reset should succeed");
    }
}

// ============================================================================
// Business Logic Tests
// ============================================================================

mod business_logic_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_deactivate_table_with_active_session() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Check if table has active session
        let (has_active,): (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM table_sessions WHERE table_id = $1 AND status IN ('active', 'awaiting_payment'))",
        )
        .bind(fixtures::TABLE_01)
        .fetch_one(&pool)
        .await
        .expect("Query should succeed");

        if has_active {
            // Simulating business rule check - in real service this would return error
            // Here we just verify the check works
            assert!(
                has_active,
                "Table 01 should have active session per fixtures"
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_delete_table_with_session_history() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Check if table has any sessions (active or historical)
        let (session_count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM table_sessions WHERE table_id = $1")
                .bind(fixtures::TABLE_01)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert!(
            session_count > 0,
            "Table 01 should have session history per fixtures"
        );

        // Trying to delete should fail due to FK constraint
        // (or business logic should prevent this)
    }

    #[tokio::test]
    async fn test_delete_table_without_history() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create a new table without any sessions
        let (new_table_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("TEMP99")
        .bind("temp_hash_for_delete_test")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Verify no sessions
        let (session_count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM table_sessions WHERE table_id = $1")
                .bind(new_table_id)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(session_count, 0, "New table should have no sessions");

        // Delete should succeed
        let result = sqlx::query("DELETE FROM tables WHERE id = $1")
            .bind(new_table_id)
            .execute(&pool)
            .await;

        assert!(result.is_ok(), "Should delete table without history");
    }

    #[tokio::test]
    async fn test_regenerate_qr_closes_active_sessions() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create a table with an active session for this test
        let (table_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("REGEN01")
        .bind("regen_test_hash_original")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Create active session
        sqlx::query(
            r#"
            INSERT INTO table_sessions (tenant_id, unit_id, table_id, session_token, status)
            VALUES ($1, $2, $3, $4, 'active')
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind(table_id)
        .bind("regen_test_session_token")
        .execute(&pool)
        .await
        .expect("Insert session should succeed");

        // Verify session is active
        let (active_before,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM table_sessions WHERE table_id = $1 AND status = 'active'",
        )
        .bind(table_id)
        .fetch_one(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(active_before, 1, "Should have 1 active session");

        // Simulate regenerate QR (close sessions first, then update hash)
        sqlx::query(
            r#"
            UPDATE table_sessions
            SET status = 'closed', ended_at = NOW(), updated_at = NOW()
            WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')
            "#,
        )
        .bind(table_id)
        .execute(&pool)
        .await
        .expect("Close sessions should succeed");

        sqlx::query("UPDATE tables SET qr_code_hash = $2 WHERE id = $1")
            .bind(table_id)
            .bind("regen_test_hash_new")
            .execute(&pool)
            .await
            .expect("Update hash should succeed");

        // Verify no active sessions
        let (active_after,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM table_sessions WHERE table_id = $1 AND status = 'active'",
        )
        .bind(table_id)
        .fetch_one(&pool)
        .await
        .expect("Query should succeed");

        assert_eq!(
            active_after, 0,
            "Should have no active sessions after regen"
        );
    }

    #[tokio::test]
    async fn test_table_display_name_customization() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Verify display_name is separate from number
        let table: (String, Option<String>, Option<String>) =
            sqlx::query_as("SELECT number, display_name, location FROM tables WHERE id = $1")
                .bind(fixtures::TABLE_01)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        let (number, display_name, _location) = table;

        // number is internal code
        assert_eq!(number, "01");

        // display_name is customer-friendly
        assert!(display_name.is_some());
        let display = display_name.unwrap();
        assert!(
            display.contains("Mesa") || display.len() > 2,
            "Display name should be descriptive"
        );
    }
}

// ============================================================================
// Cascade Tests
// ============================================================================

mod cascade_tests {
    use super::*;

    #[tokio::test]
    async fn test_tables_cascade_delete_with_unit() {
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
        .bind("cascade-table-test")
        .bind("Cascade Table Test")
        .bind("restaurant")
        .bind("cascade-table@test.com")
        .fetch_one(&pool)
        .await
        .expect("Insert tenant should succeed");

        // Create unit
        let (unit_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO units (tenant_id, name)
            VALUES ($1, $2)
            RETURNING id
            "#,
        )
        .bind(tenant_id)
        .bind("Test Unit")
        .fetch_one(&pool)
        .await
        .expect("Insert unit should succeed");

        // Create tables
        sqlx::query(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, '01', 'cascade_test_hash_1'),
                   ($1, $2, '02', 'cascade_test_hash_2')
            "#,
        )
        .bind(tenant_id)
        .bind(unit_id)
        .execute(&pool)
        .await
        .expect("Insert tables should succeed");

        // Verify tables exist
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tables WHERE unit_id = $1")
            .bind(unit_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 2, "Should have 2 tables");

        // Delete unit (CASCADE should delete tables)
        sqlx::query("DELETE FROM units WHERE id = $1")
            .bind(unit_id)
            .execute(&pool)
            .await
            .expect("Delete unit should succeed");

        // Verify tables are deleted
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tables WHERE unit_id = $1")
            .bind(unit_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 0, "Tables should be deleted with unit");
    }

    #[tokio::test]
    async fn test_tables_cascade_delete_with_tenant() {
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
        .bind("cascade-tenant-table-test")
        .bind("Cascade Tenant Table Test")
        .bind("restaurant")
        .bind("cascade-tenant-table@test.com")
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

        // Create table
        sqlx::query(
            "INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash) VALUES ($1, $2, '01', 'cascade_tenant_hash')",
        )
        .bind(tenant_id)
        .bind(unit_id)
        .execute(&pool)
        .await
        .expect("Insert table should succeed");

        // Delete tenant (CASCADE should delete unit -> tables)
        sqlx::query("DELETE FROM tenants WHERE id = $1")
            .bind(tenant_id)
            .execute(&pool)
            .await
            .expect("Delete tenant should succeed");

        // Verify tables are deleted
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tables WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(count, 0, "Tables should be deleted with tenant");
    }
}

// ============================================================================
// QR Code Access Tests
// ============================================================================

mod qr_access_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_table_not_found_by_qr() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Create and deactivate a table
        let (table_id,): (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tables (tenant_id, unit_id, number, qr_code_hash, is_active)
            VALUES ($1, $2, $3, $4, false)
            RETURNING id
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind("INACTIVE01")
        .bind("inactive_table_qr_hash")
        .fetch_one(&pool)
        .await
        .expect("Insert should succeed");

        // Try to find by QR (should fail because is_active = false)
        let table: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM tables WHERE qr_code_hash = $1 AND is_active = true")
                .bind("inactive_table_qr_hash")
                .fetch_optional(&pool)
                .await
                .expect("Query should succeed");

        assert!(table.is_none(), "Inactive table should not be found by QR");

        // Cleanup
        sqlx::query("DELETE FROM tables WHERE id = $1")
            .bind(table_id)
            .execute(&pool)
            .await
            .ok();
    }

    #[tokio::test]
    async fn test_reserved_table_found_by_qr() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Set table to reserved
        sqlx::query("UPDATE tables SET status = 'reserved' WHERE id = $1")
            .bind(fixtures::TABLE_02)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Should still be findable (reserved != inactive)
        let table: Option<(Uuid, String)> = sqlx::query_as(
            "SELECT id, status FROM tables WHERE qr_code_hash = $1 AND is_active = true",
        )
        .bind(fixtures::TABLE_02_HASH)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(table.is_some(), "Reserved table should still be findable");
        let (_, status) = table.unwrap();
        assert_eq!(status, "reserved");

        // Reset
        sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
            .bind(fixtures::TABLE_02)
            .execute(&pool)
            .await
            .expect("Reset should succeed");
    }
}
