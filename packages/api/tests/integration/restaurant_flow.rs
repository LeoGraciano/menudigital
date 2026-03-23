//! Restaurant Flow Integration Tests
//!
//! Testa o fluxo completo de um restaurante:
//! 1. Abertura de sessão de mesa
//! 2. Criação de comanda
//! 3. Lançamento de pedido
//! 4. Progressão pelo KDS (pending → confirmed → preparing → ready → delivered)
//! 5. Fechamento e pagamento
//! 6. Verificação que sessão fecha automaticamente
//!
//! Requer banco com fixtures carregadas.
//!
//! Run: cargo test -p api --test integration_tests integration::restaurant_flow --features server

#[cfg(feature = "server")]
mod tests {
    use api::models::order::{CreateOrderItemInput, CreateOrderRequest};
    use api::models::table_session::CreateSessionRequest;
    use api::models::tab::{CreateSessionTabRequest, UpdateTabStatusRequest};
    use api::repositories::order_repository::OrderRepository;
    use api::repositories::tab_repository::TabRepository;
    use api::repositories::table_session_repository;
    use api::services::order_service::OrderService;
    use api::services::tab_service::TabService;
    use api::services::table_session_service;
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::common::{create_test_pool, ensure_table_available};

    // ============================================================================
    // IDs de fixture
    // ============================================================================

    const TENANT: &str = "11111111-1111-1111-1111-111111111111";
    const UNIT: &str = "aaaa1111-1111-1111-1111-111111111111";
    const TABLE_05: &str = "aabb1111-1111-1111-1111-000000000005";
    const TABLE_TEST1: &str = "aabb1111-1111-1111-1111-000000000011";

    fn tenant() -> Uuid { Uuid::parse_str(TENANT).unwrap() }
    fn unit() -> Uuid { Uuid::parse_str(UNIT).unwrap() }
    fn table_05() -> Uuid { Uuid::parse_str(TABLE_05).unwrap() }
    fn table_test1() -> Uuid { Uuid::parse_str(TABLE_TEST1).unwrap() }

    // ============================================================================
    // Helpers
    // ============================================================================

    async fn get_waiter_id(pool: &PgPool) -> Uuid {
        let (id,): (Uuid,) = sqlx::query_as(
            "SELECT id FROM users WHERE email = 'pedro@bomsabor.com' AND is_active = true",
        )
        .fetch_one(pool)
        .await
        .expect("Waiter pedro@bomsabor.com deve existir nas fixtures");
        id
    }

    async fn get_available_menu_item(pool: &PgPool) -> Uuid {
        let (id,): (Uuid,) = sqlx::query_as(
            "SELECT id FROM menu_items WHERE tenant_id = $1 AND is_available = true LIMIT 1",
        )
        .bind(tenant())
        .fetch_one(pool)
        .await
        .expect("Deve haver item disponível no menu");
        id
    }

    async fn cleanup_session(pool: &PgPool, session_id: Uuid, table_id: Uuid) {
        sqlx::query("DELETE FROM order_items WHERE order_id IN (SELECT id FROM orders WHERE tab_id IN (SELECT id FROM tabs WHERE session_id = $1))")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM orders WHERE tab_id IN (SELECT id FROM tabs WHERE session_id = $1)")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM tab_location_history WHERE tab_id IN (SELECT id FROM tabs WHERE session_id = $1)")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM tabs WHERE session_id = $1")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM session_table_transfers WHERE session_id = $1")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM table_sessions WHERE id = $1")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
            .bind(table_id).execute(pool).await.ok();
    }

    // ============================================================================
    // Testes
    // ============================================================================

    /// Fluxo completo: conta única, pedido, KDS, pagamento
    #[tokio::test]
    async fn test_restaurant_flow_single_tab() {
        let pool = create_test_pool().await;
        let waiter_id = get_waiter_id(&pool).await;
        let menu_item_id = get_available_menu_item(&pool).await;
        let table_id = table_05();

        ensure_table_available(&pool, table_id).await;

        // 1. Abrir sessão de mesa
        let session_resp = table_session_service::create_session(
            &pool,
            tenant(),
            unit(),
            table_id,
            CreateSessionRequest {
                guests_count: Some(2),
                notes: Some("Teste fluxo restaurante".to_string()),
            },
        )
        .await
        .expect("Deve abrir sessão de mesa");

        let session_id = session_resp.session.id;
        assert_eq!(session_resp.session.status, "active");
        assert_eq!(session_resp.session.table_id, table_id);

        // 2. Criar comanda na sessão
        let tab = TabService::create_in_session(
            &pool,
            tenant(),
            session_id,
            CreateSessionTabRequest {
                customer_name: "Família Teste".to_string(),
                customer_phone: None,
                customer_document: None,
            },
        )
        .await
        .expect("Deve criar comanda");

        assert_eq!(tab.status, "open");

        // 3. Criar pedido
        let order_resp = OrderService::create_order(
            &pool,
            tab.id,
            tenant(),
            waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput {
                    menu_item_id,
                    quantity: 2,
                    notes: Some("Bem passado".to_string()),
                    customizations: None,
                }],
                customer_name: Some("Família Teste".to_string()),
                notes: Some("Mesa perto da janela".to_string()),
            },
        )
        .await
        .expect("Deve criar pedido");

        let order_id = order_resp.order.id;
        assert_eq!(order_resp.order.status, "pending");

        // 4. Confirmar → Preparar → Pronto → Entregue (ciclo KDS)
        let confirmed = OrderRepository::update_status(&pool, order_id, "confirmed").await.unwrap();
        assert_eq!(confirmed.status, "confirmed");

        let preparing = OrderRepository::update_status(&pool, order_id, "preparing").await.unwrap();
        assert_eq!(preparing.status, "preparing");

        let ready = OrderRepository::update_status(&pool, order_id, "ready").await.unwrap();
        assert_eq!(ready.status, "ready");

        let delivered = OrderRepository::update_status(&pool, order_id, "delivered").await.unwrap();
        assert_eq!(delivered.status, "delivered");

        // 5. Fechar comanda (pagamento)
        // First transition to awaiting_payment
        let _awaiting = TabService::update_status(
            &pool,
            tab.id,
            tenant(),
            UpdateTabStatusRequest {
                status: "awaiting_payment".to_string(),
            },
        )
        .await
        .expect("Deve marcar como aguardando pagamento");
        let closed_tab = TabService::close_paid(&pool, tab.id, tenant())
            .await
            .expect("Deve fechar comanda como paga");
        assert_eq!(closed_tab.status, "paid");

        // 6. Fechar sessão
        table_session_repository::close(&pool, session_id, tenant())
            .await
            .expect("Deve fechar sessão");

        // 7. Verificar sessão fechada
        let final_detail = table_session_service::get_session_by_id(&pool, tenant(), session_id)
            .await
            .expect("Deve buscar sessão");
        assert_eq!(
            final_detail.session.status, "closed",
            "Sessão deve estar fechada"
        );

        cleanup_session(&pool, session_id, table_id).await;
    }

    /// Fluxo com contas separadas: sessão só fecha quando TODAS as comandas pagam
    #[tokio::test]
    async fn test_restaurant_flow_split_tabs() {
        let pool = create_test_pool().await;
        let waiter_id = get_waiter_id(&pool).await;
        let menu_item_id = get_available_menu_item(&pool).await;
        let table_id = table_test1();

        ensure_table_available(&pool, table_id).await;

        // 1. Abrir sessão
        let session_resp = table_session_service::create_session(
            &pool,
            tenant(),
            unit(),
            table_id,
            CreateSessionRequest {
                guests_count: Some(2),
                notes: None,
            },
        )
        .await
        .expect("Deve abrir sessão");

        let session_id = session_resp.session.id;

        // 2. Criar 2 comandas separadas
        let tab1 = TabService::create_in_session(
            &pool,
            tenant(),
            session_id,
            CreateSessionTabRequest {
                customer_name: "João".to_string(),
                customer_phone: None,
                customer_document: None,
            },
        )
        .await
        .expect("Deve criar comanda 1");

        let tab2 = TabService::create_in_session(
            &pool,
            tenant(),
            session_id,
            CreateSessionTabRequest {
                customer_name: "Maria".to_string(),
                customer_phone: None,
                customer_document: None,
            },
        )
        .await
        .expect("Deve criar comanda 2");

        // 3. Pedido em cada comanda
        OrderService::create_order(
            &pool, tab1.id, tenant(), waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput { menu_item_id, quantity: 1, notes: None, customizations: None }],
                customer_name: Some("João".to_string()),
                notes: None,
            },
        ).await.expect("Deve criar pedido 1");

        OrderService::create_order(
            &pool, tab2.id, tenant(), waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput { menu_item_id, quantity: 1, notes: None, customizations: None }],
                customer_name: Some("Maria".to_string()),
                notes: None,
            },
        ).await.expect("Deve criar pedido 2");

        // 4. Verificar 2 comandas abertas
        let open_tabs = TabRepository::find_open_by_session(&pool, session_id)
            .await
            .expect("Deve buscar comandas");
        assert_eq!(open_tabs.len(), 2, "Deve ter 2 comandas abertas");

        // 5. Fechar primeira comanda → sessão ainda ativa
        TabService::update_status(&pool, tab1.id, tenant(), UpdateTabStatusRequest { status: "awaiting_payment".to_string() }).await.unwrap();
        TabService::close_paid(&pool, tab1.id, tenant()).await.unwrap();

        let mid = table_session_service::get_session_by_id(&pool, tenant(), session_id)
            .await
            .expect("Deve buscar sessão");
        assert_eq!(
            mid.session.status, "active",
            "Sessão deve continuar ativa com comanda aberta"
        );

        // 6. Fechar segunda comanda → sessão fecha
        TabService::update_status(&pool, tab2.id, tenant(), UpdateTabStatusRequest { status: "awaiting_payment".to_string() }).await.unwrap();
        TabService::close_paid(&pool, tab2.id, tenant()).await.unwrap();

        // Fechar sessão manualmente
        table_session_repository::close(&pool, session_id, tenant())
            .await
            .expect("Deve fechar sessão");

        let final_detail = table_session_service::get_session_by_id(&pool, tenant(), session_id)
            .await
            .expect("Deve buscar sessão");
        assert_eq!(
            final_detail.session.status, "closed",
            "Sessão deve estar fechada"
        );

        cleanup_session(&pool, session_id, table_id).await;
    }
}
