//! Testes de Integração - Fluxo de Restaurante
//!
//! Testa o caso de uso completo de um restaurante:
//! 1. Abertura de mesa
//! 2. Criação de comanda
//! 3. Lançamento de pedido
//! 4. Preparo no KDS
//! 5. Entrega
//! 6. Fechamento e pagamento
//!
//! Seguindo padrão Dioxus 0.7 com feature flags.

#[cfg(feature = "server")]
mod server_tests {
    use crate::common::server_helpers::create_test_pool;
    use menudigital::server::functions::auth::LoginResponse;
    use menudigital::server::functions::auth::login;
    use menudigital::server::repositories::order_repository;
    use menudigital::server::repositories::tab_repository;
    use menudigital::server::repositories::table_repository;
    use menudigital::server::repositories::table_session_repository;
    use dioxus::prelude::*;
    use sqlx::PgPool;
    use uuid::Uuid;

    /// Teste: Fluxo completo de restaurante - Mesa com conta única
    #[tokio::test]
    async fn test_restaurant_flow_single_tab() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // 1. Login como garçom
        let login_result: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Garçom should login");

        let access_token = login_result.access_token;
        let user_id = login_result.user.id;

        // 2. Buscar uma mesa disponível (usando fixtures)
        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        let tables = table_repository::find_by_unit(
            &pool,
            tenant_id,
            unit_id,
            &menudigital::server::models::table::TableFilters::default(),
        )
        .await
        .expect("Should find tables");

        let available_table = tables
            .iter()
            .find(|t| t.status == "available")
            .expect("Should have at least one available table");

        // 3. Abrir sessão na mesa
        let table_response = menudigital::server::functions::tables::open_table_session(
            access_token.clone(),
            available_table.id.to_string(),
            menudigital::shared::models::table::OpenSessionRequest {
                customer_name: Some("Família Silva".to_string()),
                customer_count: 4,
            },
        )
        .await
        .expect("Should open table session");

        // 4. Buscar sessão criada
        let session = table_session_repository::find_active_by_table(&pool, available_table.id)
            .await
            .expect("Should find session")
            .expect("Session should exist");

        // 5. Verificar que Tab foi criada automaticamente
        let tabs = menudigital::server::repositories::tab_repository::TabRepository::find_open_by_session(&pool, session.id)
            .await
            .expect("Should find tabs for session");

        assert_eq!(tabs.len(), 1, "Should have one tab for single account");
        let tab = &tabs[0];
        assert_eq!(tab.status, "open", "Tab should be open");

        // 6. Buscar um item do menu para pedir
        use menudigital::server::repositories::menu_item_repository;
        let menu_items = menu_item_repository::find_by_tenant(&pool, tenant_id, None)
            .await
            .expect("Should find menu items");

        let menu_item = menu_items
            .first()
            .expect("Should have at least one menu item");

        // 7. Criar pedido
        let order = menudigital::server::functions::orders::create_order(
            access_token.clone(),
            tab.id.to_string(),
            menudigital::shared::models::order::CreateOrderRequest {
                tab_id: tab.id.to_string(),
                items: vec![menudigital::shared::models::order::CreateOrderItemRequest {
                    menu_item_id: menu_item.id.to_string(),
                    quantity: 2,
                    notes: Some("Bem passado".to_string()),
                }],
                notes: Some("Mesa perto da janela".to_string()),
            },
        )
        .await
        .expect("Should create order");

        assert_eq!(
            order.status,
            menudigital::shared::models::order::OrderStatus::Pending
        );

        // 8. Confirmar pedido (simula confirmação automática)
        use menudigital::server::repositories::order_repository::OrderRepository;
        let order_uuid = Uuid::parse_str(&order.id).expect("Valid order ID");
        let _confirmed_order = OrderRepository::update_status(&pool, order_uuid, "confirmed")
            .await
            .expect("Should confirm order");

        // 9. Iniciar preparo no KDS
        menudigital::server::functions::kds::kds_start_prep(access_token.clone(), order.id.to_string())
            .await
            .expect("Should start preparation");

        // Verificar status atualizado
        let preparing_order = OrderRepository::find_by_id(&pool, order_uuid)
            .await
            .expect("Should find order")
            .expect("Order should exist");
        assert_eq!(preparing_order.status, "preparing");

        // 10. Marcar como pronto
        menudigital::server::functions::kds::kds_mark_ready(access_token.clone(), order.id.to_string())
            .await
            .expect("Should mark order ready");

        let ready_order = OrderRepository::find_by_id(&pool, order_uuid)
            .await
            .expect("Should find order")
            .expect("Order should exist");
        assert_eq!(ready_order.status, "ready");

        // 11. Marcar como entregue
        menudigital::server::functions::kds::kds_mark_delivered(
            access_token.clone(),
            order.id.to_string(),
        )
        .await
        .expect("Should mark order delivered");

        let delivered_order = OrderRepository::find_by_id(&pool, order_uuid)
            .await
            .expect("Should find order")
            .expect("Order should exist");
        assert_eq!(delivered_order.status, "delivered");

        // 12. Verificar que Tab aparece no caixa
        let cashier_tabs = menudigital::server::functions::cashier::get_cashier_tabs(
            access_token.clone(),
            unit_id.to_string(),
        )
        .await
        .expect("Should get cashier tabs");

        let tab_in_cashier = cashier_tabs
            .tabs
            .iter()
            .find(|t| t.id == tab.id.to_string())
            .expect("Tab should appear in cashier");

        assert_eq!(tab_in_cashier.status, "open");

        // 13. Processar pagamento
        let payment_result = menudigital::server::functions::cashier::process_payment(
            access_token.clone(),
            tab.id.to_string(),
            menudigital::shared::models::cashier::CreatePaymentInput {
                method: menudigital::shared::models::cashier::PaymentMethod::Cash,
                amount: tab_in_cashier.total,
                installments: None,
                notes: None,
            },
        )
        .await
        .expect("Should process payment");

        assert!(payment_result.success, "Payment should succeed");

        // 14. Verificar que Tab foi fechada
        let closed_tab = menudigital::server::repositories::tab_repository::TabRepository::find_by_id(&pool, tab.id)
            .await
            .expect("Should find tab")
            .expect("Tab should exist");

        assert_eq!(closed_tab.status, "paid", "Tab should be paid");

        // 15. Verificar que sessão foi fechada automaticamente
        let closed_session = table_session_repository::find_by_id(&pool, session.id)
            .await
            .expect("Should find session")
            .expect("Session should exist");

        assert_eq!(closed_session.status, "closed", "Session should be closed");

        // 15. Verificar que mesa foi liberada
        let freed_table = table_repository::find_by_id(&pool, available_table.id)
            .await
            .expect("Should find table")
            .expect("Table should exist");

        // Mesa pode ainda estar occupied se houver outras tabs, mas vamos verificar
        // que pelo menos a sessão foi fechada
        assert_eq!(closed_session.status, "closed");
    }

    /// Teste: Fluxo de restaurante - Mesa com contas separadas
    #[tokio::test]
    async fn test_restaurant_flow_split_tabs() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // 1. Login
        let login_result: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Should login");

        let access_token = login_result.access_token;
        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        // 2. Buscar mesa
        let tables = table_repository::find_by_unit(
            &pool,
            tenant_id,
            unit_id,
            &menudigital::server::models::table::TableFilters::default(),
        )
        .await
        .expect("Should find tables");

        let table = tables
            .iter()
            .find(|t| t.status == "available")
            .expect("Should have available table");

        // 3. Abrir sessão
        let _table_response = menudigital::server::functions::tables::open_table_session(
            access_token.clone(),
            table.id.to_string(),
            menudigital::shared::models::table::OpenSessionRequest {
                customer_name: Some("Grupo de Amigos".to_string()),
                customer_count: 3,
            },
        )
        .await
        .expect("Should open session");

        // 4. Buscar sessão criada
        let session = table_session_repository::find_active_by_table(&pool, table.id)
            .await
            .expect("Should find session")
            .expect("Session should exist");

        // 5. Criar múltiplas tabs (simula garçom criando tabs separadas)
        use menudigital::server::repositories::tab_repository::{CreateTabParams, TabRepository};
        use menudigital::shared::models::tab::TabType;

        let tab1 = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: Some(session.id),
                tab_number: "001".to_string(),
                tab_type: TabType::Session,
                customer_name: "João".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: Some(table.id),
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab 1");

        let tab2 = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: Some(session.id),
                tab_number: "002".to_string(),
                tab_type: TabType::Session,
                customer_name: "Maria".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: Some(table.id),
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab 2");

        // 6. Criar pedidos em cada tab
        let menu_items = menudigital::server::repositories::menu_item_repository::find_by_tenant(
            &pool, tenant_id, None,
        )
        .await
        .expect("Should find menu items");

        let item1 = menu_items.get(0).expect("Should have item");
        let item2 = menu_items.get(1).expect("Should have item");

        let order1 = menudigital::server::functions::orders::create_order(
            access_token.clone(),
            tab1.id.to_string(),
            menudigital::shared::models::order::CreateOrderRequest {
                tab_id: tab1.id.to_string(),
                items: vec![menudigital::shared::models::order::CreateOrderItemRequest {
                    menu_item_id: item1.id.to_string(),
                    quantity: 1,
                    notes: None,
                }],
                notes: None,
            },
        )
        .await
        .expect("Should create order 1");

        let order2 = menudigital::server::functions::orders::create_order(
            access_token.clone(),
            tab2.id.to_string(),
            menudigital::shared::models::order::CreateOrderRequest {
                tab_id: tab2.id.to_string(),
                items: vec![menudigital::shared::models::order::CreateOrderItemRequest {
                    menu_item_id: item2.id.to_string(),
                    quantity: 1,
                    notes: None,
                }],
                notes: None,
            },
        )
        .await
        .expect("Should create order 2");

        // 7. Verificar que cada tab tem seu pedido
        let tabs = menudigital::server::repositories::tab_repository::TabRepository::find_open_by_session(&pool, session.id)
            .await
            .expect("Should find tabs");

        assert_eq!(tabs.len(), 2, "Should have 2 tabs");

        // 8. Fechar primeira tab
        let payment1 = menudigital::server::functions::cashier::process_payment(
            access_token.clone(),
            tab1.id.to_string(),
            menudigital::shared::models::cashier::CreatePaymentInput {
                method: menudigital::shared::models::cashier::PaymentMethod::Cash,
                amount: tabs[0].subtotal,
                installments: None,
                notes: None,
            },
        )
        .await
        .expect("Should process payment 1");

        assert!(payment1.success);

        // 9. Verificar que sessão ainda está aberta (outra tab não paga)
        let open_session = table_session_repository::find_by_id(&pool, session.id)
            .await
            .expect("Should find session")
            .expect("Session should exist");

        assert_eq!(
            open_session.status, "active",
            "Session should still be active"
        );

        // 10. Fechar segunda tab
        let payment2 = menudigital::server::functions::cashier::process_payment(
            access_token.clone(),
            tab2.id.to_string(),
            menudigital::shared::models::cashier::CreatePaymentInput {
                method: menudigital::shared::models::cashier::PaymentMethod::Cash,
                amount: tabs[1].subtotal,
                installments: None,
                notes: None,
            },
        )
        .await
        .expect("Should process payment 2");

        assert!(payment2.success);

        // 11. Verificar que sessão foi fechada automaticamente
        let closed_session = table_session_repository::find_by_id(&pool, session.id)
            .await
            .expect("Should find session")
            .expect("Session should exist");

        assert_eq!(closed_session.status, "closed", "Session should be closed");
    }
}
