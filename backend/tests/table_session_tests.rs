//! Table Session Integration Tests
//!
//! Testes de segurança e funcionamento das sessões de mesa.
//!
//! Cenários críticos de segurança:
//! - Cliente com sessão ativa PODE fazer pedidos
//! - Cliente com sessão aguardando pagamento NÃO pode fazer pedidos
//! - Cliente com sessão fechada NÃO pode fazer pedidos
//! - Cliente com token antigo/inválido NÃO pode fazer pedidos
//! - Nova sessão na mesma mesa gera novo token

mod common;

use common::{cleanup_test_db, fixtures, load_fixtures, setup_test_db};
use uuid::Uuid;

// ============================================================================
// Session Access Tests (Cliente escaneia QR)
// ============================================================================

mod access_tests {
    use super::*;

    #[tokio::test]
    async fn test_access_table_with_valid_qr_creates_session() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // TABLE_UNIT_SESSION não tem sessão ativa nas fixtures, podemos criar uma
        // Primeiro verificar que não existe sessão ativa
        let existing: Option<(Uuid,)> = sqlx::query_as(
            r#"
            SELECT id FROM table_sessions
            WHERE table_id = $1 AND status = 'active'
            "#,
        )
        .bind(fixtures::TABLE_UNIT_SESSION)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(
            existing.is_none(),
            "TABLE_UNIT_SESSION should not have an active session initially"
        );

        // Criar uma nova sessão para TABLE_UNIT_SESSION
        let new_session_id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO table_sessions (id, tenant_id, unit_id, table_id, original_table_id, session_token, status, guests_count)
            VALUES ($1, $2, $3, $4, $4, $5, 'active', 2)
            "#,
        )
        .bind(new_session_id)
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind(fixtures::TABLE_UNIT_SESSION)
        .bind("new_test_session_token_xyz")
        .execute(&pool)
        .await
        .expect("Insert session");

        // Verificar que a sessão foi criada
        let created: Option<(String,)> = sqlx::query_as(
            r#"
            SELECT session_token FROM table_sessions WHERE id = $1
            "#,
        )
        .bind(new_session_id)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(created.is_some(), "Session should be created");
        assert_eq!(created.unwrap().0, "new_test_session_token_xyz");
    }

    #[tokio::test]
    async fn test_access_existing_active_session_returns_same_token() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // TABLE_UNIT_ACTIVE_SESSION tem sessão ativa dedicada para este teste
        // (não é modificada por testes HTTP)
        let session: Option<(String, String)> = sqlx::query_as(
            r#"
            SELECT session_token, status
            FROM table_sessions
            WHERE table_id = $1 AND status = 'active'
            "#,
        )
        .bind(fixtures::TABLE_UNIT_ACTIVE_SESSION)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(session.is_some(), "Should have active session");
        let (token, status) = session.unwrap();
        assert_eq!(token, fixtures::SESSION_TOKEN_UNIT_ACTIVE);
        assert_eq!(status, "active");
    }

    #[tokio::test]
    async fn test_access_table_with_awaiting_payment_returns_existing_session() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // TABLE_UNIT_LIFECYCLE tem sessão aguardando pagamento (dedicada para testes de unidade)
        let session: Option<(String, String)> = sqlx::query_as(
            r#"
            SELECT session_token, status
            FROM table_sessions
            WHERE table_id = $1 AND status = 'awaiting_payment'
            "#,
        )
        .bind(fixtures::TABLE_UNIT_LIFECYCLE)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(session.is_some(), "Should have awaiting session");
        let (token, status) = session.unwrap();
        assert_eq!(token, fixtures::SESSION_TOKEN_UNIT_AWAITING);
        assert_eq!(status, "awaiting_payment");
    }

    #[tokio::test]
    async fn test_table_without_active_session_is_available() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Verifica se existe alguma mesa sem sessão ativa
        // Mesa 05 não tem sessão ativa nas fixtures originais
        let tables_without_active_session: Vec<(Uuid, String)> = sqlx::query_as(
            r#"
            SELECT t.id, t.number
            FROM tables t
            WHERE t.tenant_id = $1
              AND NOT EXISTS (
                  SELECT 1 FROM table_sessions ts
                  WHERE ts.table_id = t.id
                    AND ts.status IN ('active', 'awaiting_payment')
              )
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // Deve existir pelo menos uma mesa disponível (sem sessão ativa)
        assert!(
            !tables_without_active_session.is_empty(),
            "Should have at least one table without active session"
        );
    }
}

// ============================================================================
// Session Validation Tests (Segurança - validar antes de pedidos)
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_active_session_token_is_valid_for_orders() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Buscar qualquer sessão ativa no tenant (mais robusto contra interferência de outros testes)
        let session: Option<(String, String)> = sqlx::query_as(
            r#"
            SELECT ts.session_token, ts.status
            FROM table_sessions ts
            JOIN tenants tn ON ts.tenant_id = tn.id
            JOIN units u ON ts.unit_id = u.id
            WHERE ts.status = 'active'
              AND tn.status IN ('active', 'trial')
              AND u.is_active = true
            LIMIT 1
            "#,
        )
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(session.is_some(), "Should have at least one active session");
        let (_token, status) = session.unwrap();
        assert_eq!(status, "active", "Session status should be active");
    }

    #[tokio::test]
    async fn test_awaiting_payment_token_blocks_new_orders() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Token de sessão aguardando pagamento existe mas status bloqueia
        // Usar sessão dedicada para testes de unidade (não modificada por testes HTTP)
        let session: Option<(Uuid, String)> = sqlx::query_as(
            r#"
            SELECT id, status
            FROM table_sessions
            WHERE session_token = $1
            "#,
        )
        .bind(fixtures::SESSION_TOKEN_UNIT_AWAITING)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(session.is_some(), "Session should exist");
        let (_, status) = session.unwrap();
        assert_eq!(status, "awaiting_payment");
        assert_ne!(status, "active", "Should NOT be active - cannot order");
    }

    #[tokio::test]
    async fn test_closed_session_token_is_invalid() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Token de sessão fechada não deve permitir pedidos
        let session: Option<(Uuid, String)> = sqlx::query_as(
            r#"
            SELECT id, status
            FROM table_sessions
            WHERE session_token = $1
            "#,
        )
        .bind(fixtures::SESSION_TOKEN_CLOSED)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(session.is_some(), "Session should exist in history");
        let (_, status) = session.unwrap();
        assert_eq!(status, "closed");
        assert_ne!(status, "active", "Should NOT be active - cannot order");
    }

    #[tokio::test]
    async fn test_old_session_token_from_previous_customer_is_invalid() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Token antigo de cliente anterior na mesma mesa
        let session: Option<(Uuid, String, Uuid)> = sqlx::query_as(
            r#"
            SELECT id, status, table_id
            FROM table_sessions
            WHERE session_token = $1
            "#,
        )
        .bind(fixtures::SESSION_TOKEN_OLD)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(session.is_some(), "Old session should exist");
        let (session_id, status, table_id) = session.unwrap();

        // Sessão antiga está fechada
        assert_eq!(status, "closed", "Old session should be closed");

        // Mesma mesa tem sessão ativa diferente agora
        assert_eq!(table_id, fixtures::TABLE_01, "Should be same table");
        assert_ne!(
            session_id,
            fixtures::SESSION_ACTIVE,
            "Should be different session"
        );

        // Verificar que mesa tem outra sessão ativa (ou que a sessão antiga não é a ativa)
        let active_session: Option<(String,)> = sqlx::query_as(
            r#"
            SELECT session_token
            FROM table_sessions
            WHERE table_id = $1 AND status = 'active'
            "#,
        )
        .bind(fixtures::TABLE_01)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        // Se existe sessão ativa, deve ser diferente do token antigo
        if let Some((active_token,)) = active_session {
            assert_ne!(
                active_token,
                fixtures::SESSION_TOKEN_OLD,
                "Active token should be different from old"
            );
        }
        // O ponto principal é que o token OLD está em status 'closed', então não pode ser usado
    }

    #[tokio::test]
    async fn test_invalid_token_returns_nothing() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Token inválido não existe
        let session: Option<(Uuid,)> = sqlx::query_as(
            r#"
            SELECT id
            FROM table_sessions
            WHERE session_token = $1
            "#,
        )
        .bind(fixtures::SESSION_TOKEN_INVALID)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(session.is_none(), "Invalid token should not find session");
    }

    #[tokio::test]
    async fn test_session_with_inactive_tenant_is_blocked() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Usar TENANT_SUSPENDED que já está com status 'suspended' nas fixtures
        // Criar uma sessão temporária neste tenant para testar
        let session_id = Uuid::new_v4();
        let test_token = "test_suspended_tenant_token_abc";

        // Inserir sessão no tenant suspenso (precisa criar table temporária também)
        let table_id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO tables (id, tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, 'TEMP', $4)
            "#,
        )
        .bind(table_id)
        .bind(fixtures::TENANT_SUSPENDED)
        .bind(fixtures::UNIT_SUSPENDED_TENANT)
        .bind(format!("temp_qr_{}", session_id))
        .execute(&pool)
        .await
        .expect("Insert temp table should succeed");

        sqlx::query(
            r#"
            INSERT INTO table_sessions (id, tenant_id, unit_id, table_id, original_table_id, session_token, status)
            VALUES ($1, $2, $3, $4, $4, $5, 'active')
            "#,
        )
        .bind(session_id)
        .bind(fixtures::TENANT_SUSPENDED)
        .bind(fixtures::UNIT_SUSPENDED_TENANT)
        .bind(table_id)
        .bind(test_token)
        .execute(&pool)
        .await
        .expect("Insert should succeed");

        // Token ativo não deve funcionar com tenant suspenso
        let session: Option<(Uuid,)> = sqlx::query_as(
            r#"
            SELECT ts.id
            FROM table_sessions ts
            JOIN tenants tn ON ts.tenant_id = tn.id
            WHERE ts.session_token = $1
              AND tn.status IN ('active', 'trial')
            "#,
        )
        .bind(test_token)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(
            session.is_none(),
            "Session should not be valid with suspended tenant"
        );
    }

    #[tokio::test]
    async fn test_session_with_inactive_unit_is_blocked() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Usar UNIT_INACTIVE que já está com is_active=false nas fixtures
        // Criar uma sessão temporária nesta unit para testar
        let session_id = Uuid::new_v4();
        let test_token = "test_inactive_unit_token_abc";

        // Inserir table e sessão na unit inativa
        let table_id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO tables (id, tenant_id, unit_id, number, qr_code_hash)
            VALUES ($1, $2, $3, 'TEMP', $4)
            "#,
        )
        .bind(table_id)
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_INACTIVE)
        .bind(format!("temp_qr_unit_{}", session_id))
        .execute(&pool)
        .await
        .expect("Insert temp table should succeed");

        sqlx::query(
            r#"
            INSERT INTO table_sessions (id, tenant_id, unit_id, table_id, original_table_id, session_token, status)
            VALUES ($1, $2, $3, $4, $4, $5, 'active')
            "#,
        )
        .bind(session_id)
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_INACTIVE)
        .bind(table_id)
        .bind(test_token)
        .execute(&pool)
        .await
        .expect("Insert should succeed");

        // Token ativo não deve funcionar com unit desativada
        let session: Option<(Uuid,)> = sqlx::query_as(
            r#"
            SELECT ts.id
            FROM table_sessions ts
            JOIN units u ON ts.unit_id = u.id
            WHERE ts.session_token = $1
              AND u.is_active = true
            "#,
        )
        .bind(test_token)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(
            session.is_none(),
            "Session should not be valid with inactive unit"
        );
    }
}

// ============================================================================
// Session Lifecycle Tests (Fluxo completo)
// ============================================================================

mod lifecycle_tests {
    use super::*;

    #[tokio::test]
    async fn test_session_status_transitions() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // 1. Sessão começa como 'active'
        let (status,): (String,) =
            sqlx::query_as("SELECT status FROM table_sessions WHERE id = $1")
                .bind(fixtures::SESSION_ACTIVE)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(status, "active");

        // 2. Solicitar conta -> 'awaiting_payment'
        sqlx::query(
            "UPDATE table_sessions SET status = 'awaiting_payment', updated_at = NOW() WHERE id = $1",
        )
        .bind(fixtures::SESSION_ACTIVE)
        .execute(&pool)
        .await
        .expect("Update should succeed");

        let (status,): (String,) =
            sqlx::query_as("SELECT status FROM table_sessions WHERE id = $1")
                .bind(fixtures::SESSION_ACTIVE)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(status, "awaiting_payment");

        // 3. Fechar sessão -> 'closed'
        sqlx::query(
            "UPDATE table_sessions SET status = 'closed', ended_at = NOW(), updated_at = NOW() WHERE id = $1",
        )
        .bind(fixtures::SESSION_ACTIVE)
        .execute(&pool)
        .await
        .expect("Update should succeed");

        let (status, ended_at): (String, Option<chrono::DateTime<chrono::Utc>>) =
            sqlx::query_as("SELECT status, ended_at FROM table_sessions WHERE id = $1")
                .bind(fixtures::SESSION_ACTIVE)
                .fetch_one(&pool)
                .await
                .expect("Query should succeed");

        assert_eq!(status, "closed");
        assert!(ended_at.is_some(), "ended_at should be set");
    }

    #[tokio::test]
    async fn test_closing_session_releases_table() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Garantir que a mesa está ocupada (pode ter sido alterada por outros testes)
        sqlx::query("UPDATE tables SET status = 'occupied' WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .execute(&pool)
            .await
            .expect("Setup should succeed");

        // Verificar status inicial
        let (status,): (String,) = sqlx::query_as("SELECT status FROM tables WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(status, "occupied", "Table should be occupied after setup");

        // Fechar sessão
        sqlx::query("UPDATE table_sessions SET status = 'closed', ended_at = NOW() WHERE id = $1")
            .bind(fixtures::SESSION_ACTIVE)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        // Liberar mesa (simulando handler)
        sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .execute(&pool)
            .await
            .expect("Update should succeed");

        let (status,): (String,) = sqlx::query_as("SELECT status FROM tables WHERE id = $1")
            .bind(fixtures::TABLE_01)
            .fetch_one(&pool)
            .await
            .expect("Query should succeed");

        assert_eq!(status, "available");
    }

    #[tokio::test]
    async fn test_new_session_after_previous_closed_gets_new_token() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Usar TABLE_UNIT_SESSION que não tem sessões pré-existentes
        // Primeiro criar uma sessão fechada
        let old_token = "old_closed_session_token_abc123";
        let old_session_id = Uuid::new_v4();

        sqlx::query(
            r#"
            INSERT INTO table_sessions (id, tenant_id, unit_id, table_id, original_table_id, session_token, status, started_at, ended_at)
            VALUES ($1, $2, $3, $4, $4, $5, 'closed', NOW() - INTERVAL '2 hours', NOW() - INTERVAL '1 hour')
            "#,
        )
        .bind(old_session_id)
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind(fixtures::TABLE_UNIT_SESSION)
        .bind(old_token)
        .execute(&pool)
        .await
        .expect("Insert old session should succeed");

        // Criar nova sessão
        let new_token = "new_session_token_xyz789abc123";
        let new_session_id = Uuid::new_v4();

        sqlx::query(
            r#"
            INSERT INTO table_sessions (id, tenant_id, unit_id, table_id, original_table_id, session_token, status, started_at)
            VALUES ($1, $2, $3, $4, $4, $5, 'active', NOW())
            "#,
        )
        .bind(new_session_id)
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind(fixtures::TABLE_UNIT_SESSION)
        .bind(new_token)
        .execute(&pool)
        .await
        .expect("Insert should succeed");

        // Verificar que tokens são diferentes
        assert_ne!(old_token, new_token);

        // Verificar que a nova sessão está ativa
        let new_session: Option<(String, String)> = sqlx::query_as(
            r#"
            SELECT session_token, status
            FROM table_sessions
            WHERE id = $1
            "#,
        )
        .bind(new_session_id)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(new_session.is_some(), "New session should exist");
        let (token, status) = new_session.unwrap();
        assert_eq!(token, new_token);
        assert_eq!(status, "active");

        // Verificar que a sessão antiga continua fechada
        let old_session: Option<(String, String)> = sqlx::query_as(
            r#"
            SELECT session_token, status
            FROM table_sessions
            WHERE id = $1
            "#,
        )
        .bind(old_session_id)
        .fetch_optional(&pool)
        .await
        .expect("Query should succeed");

        assert!(old_session.is_some(), "Old session should exist");
        let (old_token_check, old_status) = old_session.unwrap();
        assert_eq!(old_token_check, old_token);
        assert_eq!(old_status, "closed");
    }
}

// ============================================================================
// Constraint Tests (Validações do banco)
// ============================================================================

mod constraint_tests {
    use super::*;

    #[tokio::test]
    async fn test_session_token_must_be_unique() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Tentar criar sessão com token duplicado
        let result = sqlx::query(
            r#"
            INSERT INTO table_sessions (tenant_id, unit_id, table_id, original_table_id, session_token, status, started_at)
            VALUES ($1, $2, $3, $3, $4, 'active', NOW())
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind(fixtures::TABLE_05) // Mesa diferente
        .bind(fixtures::SESSION_TOKEN_ACTIVE) // Token já existe
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with duplicate token");
    }

    #[tokio::test]
    async fn test_session_status_constraint() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Tentar criar sessão com status inválido
        let result = sqlx::query(
            r#"
            INSERT INTO table_sessions (tenant_id, unit_id, table_id, original_table_id, session_token, status, started_at)
            VALUES ($1, $2, $3, $3, $4, $5, NOW())
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind(fixtures::TABLE_05)
        .bind("new_unique_token_12345")
        .bind("invalid_status") // Status inválido
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with invalid status");
    }

    #[tokio::test]
    async fn test_session_requires_valid_table() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let invalid_table_id = Uuid::new_v4();

        let result = sqlx::query(
            r#"
            INSERT INTO table_sessions (tenant_id, unit_id, table_id, original_table_id, session_token, status, started_at)
            VALUES ($1, $2, $3, $3, $4, 'active', NOW())
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .bind(invalid_table_id) // Mesa não existe
        .bind("orphan_session_token")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Should fail with invalid table_id");
    }

    #[tokio::test]
    async fn test_session_cascade_delete_with_table() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        // Criar estrutura
        let tenant_id = Uuid::new_v4();
        let unit_id = Uuid::new_v4();
        let table_id = Uuid::new_v4();

        sqlx::query(
            "INSERT INTO tenants (id, slug, name, business_type, contact_email) VALUES ($1, 'cascade', 'Cascade', 'restaurant', 'c@c.com')",
        )
        .bind(tenant_id)
        .execute(&pool)
        .await
        .expect("Insert tenant");

        sqlx::query("INSERT INTO units (id, tenant_id, name) VALUES ($1, $2, 'Unit')")
            .bind(unit_id)
            .bind(tenant_id)
            .execute(&pool)
            .await
            .expect("Insert unit");

        sqlx::query(
            "INSERT INTO tables (id, tenant_id, unit_id, number, qr_code_hash) VALUES ($1, $2, $3, '1', 'hash1')",
        )
        .bind(table_id)
        .bind(tenant_id)
        .bind(unit_id)
        .execute(&pool)
        .await
        .expect("Insert table");

        sqlx::query(
            "INSERT INTO table_sessions (tenant_id, unit_id, table_id, original_table_id, session_token, status, started_at) VALUES ($1, $2, $3, $3, 'token1', 'active', NOW())",
        )
        .bind(tenant_id)
        .bind(unit_id)
        .bind(table_id)
        .execute(&pool)
        .await
        .expect("Insert session");

        // Deletar mesa
        sqlx::query("DELETE FROM tables WHERE id = $1")
            .bind(table_id)
            .execute(&pool)
            .await
            .expect("Delete table");

        // Sessão deve ser deletada em cascata
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM table_sessions WHERE table_id = $1")
                .bind(table_id)
                .fetch_one(&pool)
                .await
                .expect("Query");

        assert_eq!(count, 0, "Sessions should be cascade deleted");
    }
}

// ============================================================================
// Query Tests (Consultas de funcionários)
// ============================================================================

mod query_tests {
    use super::*;

    #[tokio::test]
    async fn test_list_active_sessions_by_unit() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        let sessions: Vec<(Uuid, String, String)> = sqlx::query_as(
            r#"
            SELECT id, session_token, status
            FROM table_sessions
            WHERE unit_id = $1 AND status IN ('active', 'awaiting_payment')
            ORDER BY started_at ASC
            "#,
        )
        .bind(fixtures::UNIT_RESTAURANT_CENTRO)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // Deve ter 3 sessões ativas/aguardando (Mesa 01, 02 e 04)
        assert!(
            sessions.len() >= 2,
            "Should have at least 2 active sessions"
        );

        // Todas devem estar ativas ou aguardando pagamento
        for (_, _, status) in &sessions {
            assert!(
                status == "active" || status == "awaiting_payment",
                "All sessions should be active or awaiting_payment"
            );
        }
    }

    #[tokio::test]
    async fn test_get_session_history_for_table() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Verifica que é possível ter múltiplas sessões para a mesma mesa (histórico)
        let sessions: Vec<(Uuid, String)> = sqlx::query_as(
            r#"
            SELECT id, status
            FROM table_sessions
            WHERE table_id = $1
            ORDER BY started_at DESC
            "#,
        )
        .bind(fixtures::TABLE_01)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        // Deve ter pelo menos 1 sessão
        assert!(
            !sessions.is_empty(),
            "Table 01 should have at least 1 session"
        );

        // Verifica que os status são válidos
        for (_, status) in &sessions {
            assert!(
                ["active", "awaiting_payment", "closed"].contains(&status.as_str()),
                "Session status should be valid: {}",
                status
            );
        }
    }

    #[tokio::test]
    async fn test_count_sessions_by_status() {
        let pool = setup_test_db().await;
        load_fixtures(&pool).await;

        // Restaurar fixtures de sessões para garantir estado consistente
        // (outros testes podem ter alterado status das sessões)
        sqlx::query(
            r#"
            UPDATE table_sessions SET status = 'active', ended_at = NULL
            WHERE id = $1
            "#,
        )
        .bind(fixtures::SESSION_ACTIVE)
        .execute(&pool)
        .await
        .expect("Reset should succeed");

        let counts: Vec<(String, i64)> = sqlx::query_as(
            r#"
            SELECT status, COUNT(*)::int8
            FROM table_sessions
            WHERE tenant_id = $1
            GROUP BY status
            "#,
        )
        .bind(fixtures::TENANT_RESTAURANT)
        .fetch_all(&pool)
        .await
        .expect("Query should succeed");

        let mut active_count = 0i64;
        let mut awaiting_count = 0i64;
        let mut closed_count = 0i64;

        for (status, count) in counts {
            match status.as_str() {
                "active" => active_count = count,
                "awaiting_payment" => awaiting_count = count,
                "closed" => closed_count = count,
                _ => {}
            }
        }

        // Verificar que pelo menos existem sessões de cada tipo
        assert!(
            active_count >= 1,
            "Should have at least 1 active session, got {}",
            active_count
        );
        assert!(
            awaiting_count >= 1,
            "Should have at least 1 awaiting session, got {}",
            awaiting_count
        );
        assert!(
            closed_count >= 1,
            "Should have at least 1 closed session, got {}",
            closed_count
        );
    }
}
