//! KDS Flow Integration Tests
//!
//! Testa o fluxo completo do Kitchen Display System:
//! 1. Pedido criado por garçom (pending)
//! 2. Confirmação (confirmed)
//! 3. Cozinheiro inicia preparo (preparing)
//! 4. Marca como pronto (ready)
//! 5. Cumim entrega (delivered)
//!
//! Usa OrderRepository diretamente (server functions KDS requerem contexto HTTP).
//! Requer banco com fixtures carregadas.
//!
//! Run: cargo test -p api --test integration_tests integration::kds_flow --features server

#[cfg(feature = "server")]
mod tests {
    use api::models::order::{CreateOrderItemInput, CreateOrderRequest};
    use api::repositories::order_repository::OrderRepository;
    use api::services::order_service::OrderService;
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::common::create_test_pool;

    // ============================================================================
    // IDs de fixture
    // ============================================================================

    const TENANT: &str = "11111111-1111-1111-1111-111111111111";
    const UNIT: &str = "aaaa1111-1111-1111-1111-111111111111";

    fn tenant() -> Uuid { Uuid::parse_str(TENANT).unwrap() }
    fn unit() -> Uuid { Uuid::parse_str(UNIT).unwrap() }

    // ============================================================================
    // Helpers
    // ============================================================================

    async fn get_waiter_id(pool: &PgPool) -> Uuid {
        let (id,): (Uuid,) = sqlx::query_as(
            "SELECT id FROM users WHERE email = 'pedro@bomsabor.com' AND is_active = true",
        )
        .fetch_one(pool)
        .await
        .expect("Garçom deve existir nas fixtures");
        id
    }

    async fn get_kitchen_item(pool: &PgPool) -> Uuid {
        let result: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM menu_items WHERE tenant_id = $1 AND destination = 'kitchen' AND is_available = true LIMIT 1",
        )
        .bind(tenant())
        .fetch_optional(pool)
        .await
        .unwrap();

        if let Some((id,)) = result { return id; }

        let (id,): (Uuid,) = sqlx::query_as(
            "SELECT id FROM menu_items WHERE tenant_id = $1 AND is_available = true LIMIT 1",
        )
        .bind(tenant())
        .fetch_one(pool)
        .await
        .expect("Deve haver item de menu disponível");
        id
    }

    async fn get_bar_item(pool: &PgPool) -> Uuid {
        let result: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM menu_items WHERE tenant_id = $1 AND destination = 'bar' AND is_available = true LIMIT 1",
        )
        .bind(tenant())
        .fetch_optional(pool)
        .await
        .unwrap();

        if let Some((id,)) = result { return id; }

        let (id,): (Uuid,) = sqlx::query_as(
            "SELECT id FROM menu_items WHERE tenant_id = $1 AND is_available = true LIMIT 1",
        )
        .bind(tenant())
        .fetch_one(pool)
        .await
        .expect("Deve haver item de menu disponível");
        id
    }

    async fn create_temp_tab(pool: &PgPool, label: &str) -> Uuid {
        let id = Uuid::new_v4();
        sqlx::query(
            r#"INSERT INTO tabs (id, tenant_id, unit_id, tab_number, type, customer_name, status,
               subtotal, total, minimum_consumption, opened_at)
               VALUES ($1, $2, $3, $4, 'standalone', $5, 'open', 0, 0, 0, NOW())"#,
        )
        .bind(id)
        .bind(tenant())
        .bind(unit())
        .bind(format!("KDS-TEST-{}", label))
        .bind(format!("Cliente KDS {}", label))
        .execute(pool)
        .await
        .expect("Deve criar tab temporária");
        id
    }

    async fn cleanup_tab(pool: &PgPool, tab_id: Uuid) {
        sqlx::query("DELETE FROM order_items WHERE order_id IN (SELECT id FROM orders WHERE tab_id = $1)")
            .bind(tab_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM orders WHERE tab_id = $1")
            .bind(tab_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM tabs WHERE id = $1")
            .bind(tab_id).execute(pool).await.ok();
    }

    // ============================================================================
    // Testes
    // ============================================================================

    /// Fluxo completo do KDS para pedido de cozinha
    #[tokio::test]
    async fn test_kds_flow_kitchen_order() {
        let pool = create_test_pool().await;
        let waiter_id = get_waiter_id(&pool).await;
        let kitchen_item_id = get_kitchen_item(&pool).await;
        let tab_id = create_temp_tab(&pool, "kitchen").await;

        // 1. Pedido (pending)
        let order_resp = OrderService::create_order(
            &pool,
            tab_id,
            tenant(),
            waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput {
                    menu_item_id: kitchen_item_id,
                    quantity: 1,
                    notes: Some("Urgente".to_string()),
                    customizations: None,
                }],
                customer_name: Some("Cliente KDS Kitchen".to_string()),
                notes: None,
            },
        )
        .await
        .expect("Deve criar pedido");

        let order_id = order_resp.order.id;
        assert_eq!(order_resp.order.status, "pending");

        // 2. Confirmar (aparece no KDS)
        let confirmed = OrderRepository::update_status(&pool, order_id, "confirmed").await.unwrap();
        assert_eq!(confirmed.status, "confirmed");

        // 3. Cozinha inicia preparo
        let preparing = OrderRepository::update_status(&pool, order_id, "preparing").await.unwrap();
        assert_eq!(preparing.status, "preparing");

        // Verificar estado atual no DB
        let current = OrderRepository::find_by_id(&pool, order_id)
            .await
            .unwrap()
            .expect("Pedido deve existir");
        assert_eq!(current.status, "preparing");

        // 4. Cozinha marca pronto
        let ready = OrderRepository::update_status(&pool, order_id, "ready").await.unwrap();
        assert_eq!(ready.status, "ready");

        // 5. Cumim entrega
        let delivered = OrderRepository::update_status(&pool, order_id, "delivered").await.unwrap();
        assert_eq!(delivered.status, "delivered");

        // Estado final
        let final_order = OrderRepository::find_by_id(&pool, order_id)
            .await
            .unwrap()
            .expect("Pedido deve existir");
        assert_eq!(final_order.status, "delivered");

        cleanup_tab(&pool, tab_id).await;
    }

    /// Fluxo KDS para pedido de bar
    #[tokio::test]
    async fn test_kds_flow_bar_order() {
        let pool = create_test_pool().await;
        let waiter_id = get_waiter_id(&pool).await;
        let bar_item_id = get_bar_item(&pool).await;
        let tab_id = create_temp_tab(&pool, "bar").await;

        let order_resp = OrderService::create_order(
            &pool,
            tab_id,
            tenant(),
            waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput {
                    menu_item_id: bar_item_id,
                    quantity: 2,
                    notes: Some("Sem gelo".to_string()),
                    customizations: None,
                }],
                customer_name: None,
                notes: None,
            },
        )
        .await
        .expect("Deve criar pedido de bar");

        let order_id = order_resp.order.id;
        assert_eq!(order_resp.order.status, "pending");

        OrderRepository::update_status(&pool, order_id, "confirmed").await.unwrap();
        OrderRepository::update_status(&pool, order_id, "preparing").await.unwrap();
        OrderRepository::update_status(&pool, order_id, "ready").await.unwrap();
        let delivered = OrderRepository::update_status(&pool, order_id, "delivered").await.unwrap();
        assert_eq!(delivered.status, "delivered");

        cleanup_tab(&pool, tab_id).await;
    }

    /// Cancelamento no KDS (antes de preparar)
    #[tokio::test]
    async fn test_kds_order_cancellation() {
        let pool = create_test_pool().await;
        let waiter_id = get_waiter_id(&pool).await;
        let item_id = get_kitchen_item(&pool).await;
        let tab_id = create_temp_tab(&pool, "cancel").await;

        let order_resp = OrderService::create_order(
            &pool,
            tab_id,
            tenant(),
            waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput {
                    menu_item_id: item_id,
                    quantity: 1,
                    notes: None,
                    customizations: None,
                }],
                customer_name: None,
                notes: None,
            },
        )
        .await
        .expect("Deve criar pedido");

        let order_id = order_resp.order.id;

        OrderRepository::update_status(&pool, order_id, "confirmed").await.unwrap();

        let cancelled = OrderRepository::cancel(&pool, order_id, Some("Cliente desistiu"))
            .await
            .expect("Deve cancelar pedido");

        assert_eq!(cancelled.status, "cancelled");
        assert_eq!(
            cancelled.cancellation_reason.as_deref(),
            Some("Cliente desistiu")
        );

        cleanup_tab(&pool, tab_id).await;
    }

    /// Múltiplos pedidos na mesma tab com ciclos independentes
    #[tokio::test]
    async fn test_kds_multiple_orders_same_tab() {
        let pool = create_test_pool().await;
        let waiter_id = get_waiter_id(&pool).await;
        let item_id = get_kitchen_item(&pool).await;
        let tab_id = create_temp_tab(&pool, "multi-order").await;

        let order1 = OrderService::create_order(
            &pool, tab_id, tenant(), waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput { menu_item_id: item_id, quantity: 1, notes: None, customizations: None }],
                customer_name: None,
                notes: Some("Pedido 1".to_string()),
            },
        ).await.expect("Deve criar pedido 1");

        let order2 = OrderService::create_order(
            &pool, tab_id, tenant(), waiter_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput { menu_item_id: item_id, quantity: 2, notes: None, customizations: None }],
                customer_name: None,
                notes: Some("Pedido 2".to_string()),
            },
        ).await.expect("Deve criar pedido 2");

        let id1 = order1.order.id;
        let id2 = order2.order.id;

        // Order1: ciclo completo
        OrderRepository::update_status(&pool, id1, "confirmed").await.unwrap();
        OrderRepository::update_status(&pool, id1, "preparing").await.unwrap();
        OrderRepository::update_status(&pool, id1, "ready").await.unwrap();
        OrderRepository::update_status(&pool, id1, "delivered").await.unwrap();

        // Order2: cancelado
        OrderRepository::update_status(&pool, id2, "confirmed").await.unwrap();
        OrderRepository::cancel(&pool, id2, Some("Esgotado")).await.unwrap();

        let f1 = OrderRepository::find_by_id(&pool, id1).await.unwrap().unwrap();
        let f2 = OrderRepository::find_by_id(&pool, id2).await.unwrap().unwrap();

        assert_eq!(f1.status, "delivered");
        assert_eq!(f2.status, "cancelled");

        cleanup_tab(&pool, tab_id).await;
    }
}
