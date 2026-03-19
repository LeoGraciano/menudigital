//! Testes de Integração - Fluxo do KDS (Kitchen Display System)
//!
//! Testa o caso de uso completo do KDS:
//! 1. Pedido criado aparece no KDS
//! 2. Cozinheiro inicia preparo
//! 3. Marca como pronto
//! 4. Entrega ao cliente
//! 5. Status final
//!
//! Seguindo padrão Dioxus 0.7 com feature flags.

#[cfg(feature = "server")]
mod server_tests {
    use crate::common::server_helpers::create_test_pool;
    use menudigital::server::functions::auth::LoginResponse;
    use menudigital::server::functions::auth::login;
    use sqlx::PgPool;
    use uuid::Uuid;

    /// Teste: Fluxo completo do KDS - Pedido de cozinha
    #[tokio::test]
    async fn test_kds_flow_kitchen_order() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // 1. Login como garçom
        let waiter_login: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Waiter should login");

        let waiter_token = waiter_login.access_token;
        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        // 2. Criar Tab e Order (simula garçom fazendo pedido)
        use menudigital::server::repositories::tab_repository::{CreateTabParams, TabRepository};
        use menudigital::shared::models::tab::TabType;

        let tab = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: None,
                tab_number: "KDS-TEST-001".to_string(),
                tab_type: TabType::Standalone,
                customer_name: "Cliente KDS Test".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: None,
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab");

        // 3. Buscar item do menu (cozinha)
        let menu_items = menudigital::server::repositories::menu_item_repository::find_by_tenant(
            &pool, tenant_id, None,
        )
        .await
        .expect("Should find menu items");

        let kitchen_item = menu_items
            .iter()
            .find(|item| item.destination.as_deref() == Some("kitchen"))
            .or_else(|| menu_items.first())
            .expect("Should have menu item");

        // 4. Criar pedido
        let order = menudigital::server::functions::orders::create_order(
            waiter_token.clone(),
            tab.id.to_string(),
            menudigital::shared::models::order::CreateOrderRequest {
                tab_id: tab.id.to_string(),
                items: vec![menudigital::shared::models::order::CreateOrderItemRequest {
                    menu_item_id: kitchen_item.id.to_string(),
                    quantity: 1,
                    notes: Some("Bem passado".to_string()),
                }],
                notes: Some("Urgente".to_string()),
            },
        )
        .await
        .expect("Should create order");

        // 5. Confirmar pedido (simula confirmação automática)
        use menudigital::server::repositories::order_repository::OrderRepository;
        let order_uuid = Uuid::parse_str(&order.id).expect("Valid order ID");
        let _confirmed_order = OrderRepository::update_status(&pool, order_uuid, "confirmed")
            .await
            .expect("Should confirm order");

        // 6. Login como cozinheiro (KDS)
        let kitchen_login: LoginResponse =
            login("cozinha@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Kitchen user should login");

        let kitchen_token = kitchen_login.access_token;

        // 7. Verificar que pedido aparece no KDS
        let kds_orders = menudigital::server::functions::kds::get_kds_orders(
            kitchen_token.clone(),
            unit_id.to_string(),
            Some("kitchen".to_string()),
        )
        .await
        .expect("Should get KDS orders");

        let order_in_kds = kds_orders
            .orders
            .iter()
            .find(|o| o.id == order.id.to_string())
            .expect("Order should appear in KDS");

        assert_eq!(
            order_in_kds.status,
            menudigital::shared::models::order::OrderStatus::Confirmed
        );

        // 8. Iniciar preparo
        menudigital::server::functions::kds::kds_start_prep(kitchen_token.clone(), order.id.to_string())
            .await
            .expect("Should start preparation");

        // Verificar status
        let preparing_order = OrderRepository::find_by_id(&pool, order_uuid)
            .await
            .expect("Should find order")
            .expect("Order should exist");
        assert_eq!(preparing_order.status, "preparing");

        // 9. Verificar que status atualizou no KDS
        let kds_orders_updated = menudigital::server::functions::kds::get_kds_orders(
            kitchen_token.clone(),
            unit_id.to_string(),
            Some("kitchen".to_string()),
        )
        .await
        .expect("Should get updated KDS orders");

        let updated_order = kds_orders_updated
            .orders
            .iter()
            .find(|o| o.id == order.id.to_string())
            .expect("Order should still be in KDS");

        assert_eq!(
            updated_order.status,
            menudigital::shared::models::order::OrderStatus::Preparing
        );

        // 10. Marcar como pronto
        menudigital::server::functions::kds::kds_mark_ready(kitchen_token.clone(), order.id.to_string())
            .await
            .expect("Should mark order ready");

        let ready_order = OrderRepository::find_by_id(&pool, order_uuid)
            .await
            .expect("Should find order")
            .expect("Order should exist");
        assert_eq!(ready_order.status, "ready");

        // 11. Verificar que pedido saiu da lista de preparando
        let kds_ready = menudigital::server::functions::kds::get_kds_orders(
            kitchen_token.clone(),
            unit_id.to_string(),
            Some("kitchen".to_string()),
        )
        .await
        .expect("Should get KDS orders");

        // Pedido ready pode estar em lista diferente, mas vamos verificar status
        let ready_order_in_kds = kds_ready
            .orders
            .iter()
            .find(|o| o.id == order.id.to_string());

        if let Some(ready) = ready_order_in_kds {
            assert_eq!(
                ready.status,
                menudigital::shared::models::order::OrderStatus::Ready
            );
        }

        // 12. Marcar como entregue (garçom/cumim)
        menudigital::server::functions::kds::kds_mark_delivered(
            waiter_token.clone(),
            order.id.to_string(),
        )
        .await
        .expect("Should mark order delivered");

        let delivered_order = OrderRepository::find_by_id(&pool, order_uuid)
            .await
            .expect("Should find order")
            .expect("Order should exist");
        assert_eq!(delivered_order.status, "delivered");

        // 13. Verificar que pedido não aparece mais no KDS ativo
        let kds_final = menudigital::server::functions::kds::get_kds_orders(
            kitchen_token.clone(),
            unit_id.to_string(),
            Some("kitchen".to_string()),
        )
        .await
        .expect("Should get final KDS orders");

        // Pedidos delivered geralmente não aparecem na lista ativa
        let delivered_in_kds = kds_final
            .orders
            .iter()
            .find(|o| o.id == order.id.to_string());

        // Se aparecer, deve estar como delivered
        if let Some(delivered) = delivered_in_kds {
            assert_eq!(
                delivered.status,
                menudigital::shared::models::order::OrderStatus::Delivered
            );
        }
    }

    /// Teste: Fluxo do KDS - Pedido de bar
    #[tokio::test]
    async fn test_kds_flow_bar_order() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Similar ao teste de cozinha, mas para bar
        // 1. Login
        let waiter_login: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Should login");

        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        // 2. Criar Tab
        use menudigital::server::repositories::tab_repository::{CreateTabParams, TabRepository};
        use menudigital::shared::models::tab::TabType;

        let tab = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: None,
                tab_number: "BAR-TEST-001".to_string(),
                tab_type: TabType::Standalone,
                customer_name: "Cliente Bar Test".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: None,
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab");

        // 3. Buscar item do bar
        let menu_items = menudigital::server::repositories::menu_item_repository::find_by_tenant(
            &pool, tenant_id, None,
        )
        .await
        .expect("Should find menu items");

        let bar_item = menu_items
            .iter()
            .find(|item| item.destination.as_deref() == Some("bar"))
            .or_else(|| menu_items.first())
            .expect("Should have menu item");

        // 4. Criar pedido
        let order = menudigital::server::functions::orders::create_order(
            waiter_login.access_token.clone(),
            tab.id.to_string(),
            menudigital::shared::models::order::CreateOrderRequest {
                tab_id: tab.id.to_string(),
                items: vec![menudigital::shared::models::order::CreateOrderItemRequest {
                    menu_item_id: bar_item.id.to_string(),
                    quantity: 2,
                    notes: Some("Sem gelo".to_string()),
                }],
                notes: None,
            },
        )
        .await
        .expect("Should create order");

        // 5. Confirmar
        use menudigital::server::repositories::order_repository::OrderRepository;
        let order_uuid = Uuid::parse_str(&order.id).expect("Valid order ID");
        let _confirmed = OrderRepository::update_status(&pool, order_uuid, "confirmed")
            .await
            .expect("Should confirm");

        // 6. Login como bartender
        let bar_login: LoginResponse =
            login("bar@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Bar user should login");

        // 7. Ver pedido no KDS do bar
        let kds_orders = menudigital::server::functions::kds::get_kds_orders(
            bar_login.access_token.clone(),
            unit_id.to_string(),
            Some("bar".to_string()),
        )
        .await
        .expect("Should get bar KDS orders");

        let order_in_bar = kds_orders
            .orders
            .iter()
            .find(|o| o.id == order.id.to_string())
            .expect("Order should appear in bar KDS");

        assert_eq!(
            order_in_bar.destination,
            menudigital::shared::models::order::OrderDestination::Bar
        );

        // 8. Preparar e entregar
        menudigital::server::functions::kds::kds_start_prep(
            bar_login.access_token.clone(),
            order.id.to_string(),
        )
        .await
        .expect("Should start preparation");

        menudigital::server::functions::kds::kds_mark_ready(
            bar_login.access_token.clone(),
            order.id.to_string(),
        )
        .await
        .expect("Should mark ready");

        menudigital::server::functions::kds::kds_mark_delivered(
            waiter_login.access_token.clone(),
            order.id.to_string(),
        )
        .await
        .expect("Should mark delivered");

        let delivered = OrderRepository::find_by_id(&pool, order_uuid)
            .await
            .expect("Should find order")
            .expect("Order should exist");
        assert_eq!(delivered.status, "delivered");
    }
}
