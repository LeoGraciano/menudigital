//! Common test utilities
//!
//! Provides database setup, fixtures, and HTTP test helpers.

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

// Re-export for tests
pub use sqlx;

/// Setup test database connection
/// The database is created and managed by the test.sh script
pub async fn setup_test_db() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set - run tests via scripts/test.sh");

    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Load fixtures into the database
pub async fn load_fixtures(pool: &PgPool) {
    // Fixtures are loaded by the test.sh script
    // This function is kept for backward compatibility
    let _ = pool;
}

/// Cleanup test database (no-op, managed by test.sh)
pub async fn cleanup_test_db(_pool: &PgPool) {
    // Cleanup is handled by test.sh script
    // This function is kept for backward compatibility
}

/// Test fixture UUIDs for easy reference
pub mod fixtures {
    use uuid::Uuid;

    // Tenants
    pub const TENANT_RESTAURANT: Uuid = Uuid::from_u128(0x11111111_1111_1111_1111_111111111111);
    pub const TENANT_PUB: Uuid = Uuid::from_u128(0x22222222_2222_2222_2222_222222222222);
    pub const TENANT_HYBRID: Uuid = Uuid::from_u128(0x33333333_3333_3333_3333_333333333333);
    // Tenant SUSPENSO - comportamento diferenciado por role
    // tenant_admin: PODE acessar (relatórios, situação da conta)
    // employee/waiter/etc: NÃO pode acessar (operacional) - retorna 404
    pub const TENANT_SUSPENDED: Uuid = Uuid::from_u128(0x99999999_9999_9999_9999_999999999999);
    pub const USER_SUSPENDED_TENANT_ADMIN: Uuid =
        Uuid::from_u128(0x99999999_0000_0000_0000_000000000001);
    pub const USER_SUSPENDED_TENANT_EMPLOYEE: Uuid =
        Uuid::from_u128(0x99999999_0000_0000_0000_000000000002);
    pub const EMAIL_SUSPENDED_TENANT_ADMIN: &str = "admin@suspenso.com";
    pub const EMAIL_SUSPENDED_TENANT_EMPLOYEE: &str = "funcionario@suspenso.com";

    // Units
    pub const UNIT_RESTAURANT_CENTRO: Uuid =
        Uuid::from_u128(0xaaaa1111_1111_1111_1111_111111111111);
    pub const UNIT_RESTAURANT_SHOPPING: Uuid =
        Uuid::from_u128(0xaaaa2222_2222_2222_2222_222222222222);
    pub const UNIT_PUB: Uuid = Uuid::from_u128(0xbbbb1111_1111_1111_1111_111111111111);
    // Unit do TENANT_SUSPENDED - para testes de bloqueio por tenant suspenso
    pub const UNIT_SUSPENDED_TENANT: Uuid = Uuid::from_u128(0xdddd9999_9999_9999_9999_999999999999);
    // Unit INATIVA - para testes de bloqueio de operações
    pub const UNIT_INACTIVE: Uuid = Uuid::from_u128(0xaaaa9999_9999_9999_9999_999999999999);

    // Users - Platform
    pub const USER_SUPER_ADMIN: Uuid = Uuid::from_u128(0x00000000_0000_0000_0000_000000000001);
    pub const USER_STAFF_ADMIN: Uuid = Uuid::from_u128(0x00000000_0000_0000_0000_000000000002);

    // Users - Restaurant
    pub const USER_RESTAURANT_ADMIN: Uuid = Uuid::from_u128(0x11111111_0000_0000_0000_000000000001);
    pub const USER_RESTAURANT_MANAGER: Uuid =
        Uuid::from_u128(0x11111111_0000_0000_0000_000000000002);
    pub const USER_RESTAURANT_EMPLOYEE_WAITER: Uuid =
        Uuid::from_u128(0x11111111_0000_0000_0000_000000000003);
    pub const USER_RESTAURANT_EMPLOYEE_KITCHEN: Uuid =
        Uuid::from_u128(0x11111111_0000_0000_0000_000000000004);
    pub const USER_RESTAURANT_EMPLOYEE_CASHIER: Uuid =
        Uuid::from_u128(0x11111111_0000_0000_0000_000000000005);
    pub const USER_INACTIVE: Uuid = Uuid::from_u128(0x11111111_0000_0000_0000_000000000099);

    // Users - Pub
    pub const USER_PUB_ADMIN: Uuid = Uuid::from_u128(0x22222222_0000_0000_0000_000000000001);
    pub const USER_PUB_EMPLOYEE_RECEPTION: Uuid =
        Uuid::from_u128(0x22222222_0000_0000_0000_000000000002);
    pub const USER_PUB_EMPLOYEE_WAITER: Uuid =
        Uuid::from_u128(0x22222222_0000_0000_0000_000000000003);

    // Users - Hybrid (GastroBar)
    pub const USER_HYBRID_ADMIN: Uuid = Uuid::from_u128(0x33333333_0000_0000_0000_000000000001);

    // Tables - Salão Principal
    pub const TABLE_01: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000001);
    pub const TABLE_02: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000002);
    pub const TABLE_03: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000003);
    pub const TABLE_04: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000004);
    pub const TABLE_05: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000005);
    // Tables - Varanda
    pub const TABLE_V1: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000006);
    pub const TABLE_V2: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000007);
    // Tables - VIP
    pub const TABLE_VIP1: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000008);
    // Tables - Bar
    pub const TABLE_BAR1: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000009);
    pub const TABLE_BAR2: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_00000000000a);
    // Table dedicada para testes de ativação/desativação (sem sessão)
    pub const TABLE_TEST_ACTIVATION: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000011);
    // Tables dedicadas para testes de unidade de sessão (sem sessão)
    pub const TABLE_UNIT_SESSION: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000012);
    pub const TABLE_UNIT_LIFECYCLE: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000013);
    // Table dedicada para testes de sessão ativa (COM sessão ativa - NÃO MODIFICAR)
    pub const TABLE_UNIT_ACTIVE_SESSION: Uuid =
        Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000014);
    // Table INATIVA - para testes de bloqueio de operações
    pub const TABLE_INACTIVE: Uuid = Uuid::from_u128(0xaabb1111_1111_1111_1111_000000000099);

    // Table QR Hashes
    pub const TABLE_01_HASH: &str = "qr_table_01_abc123";
    pub const TABLE_02_HASH: &str = "qr_table_02_def456";

    // Tables - Pub Irlandês (tenant 22222...)
    pub const TABLE_PUB_01: Uuid = Uuid::from_u128(0xaabb2222_2222_2222_2222_000000000001);
    pub const TABLE_PUB_02: Uuid = Uuid::from_u128(0xaabb2222_2222_2222_2222_000000000002);
    pub const TABLE_PUB_03: Uuid = Uuid::from_u128(0xaabb2222_2222_2222_2222_000000000003);

    // Areas (Pub)
    pub const AREA_BAR: Uuid = Uuid::from_u128(0xccdd2222_2222_2222_2222_000000000001);
    pub const AREA_MAIN_HALL: Uuid = Uuid::from_u128(0xccdd2222_2222_2222_2222_000000000002);
    pub const AREA_VIP: Uuid = Uuid::from_u128(0xccdd2222_2222_2222_2222_000000000003);
    pub const AREA_DANCE_FLOOR: Uuid = Uuid::from_u128(0xccdd2222_2222_2222_2222_000000000004);
    // Area INATIVA - para testes de bloqueio de operações
    pub const AREA_INACTIVE: Uuid = Uuid::from_u128(0xccdd2222_2222_2222_2222_000000000099);

    // Unit - Hybrid (GastroBar)
    pub const UNIT_HYBRID: Uuid = Uuid::from_u128(0xcccc1111_1111_1111_1111_111111111111);

    // Tables - GastroBar (Hybrid - tenant 33333...)
    pub const TABLE_GASTRO_G01: Uuid = Uuid::from_u128(0xaabb3333_3333_3333_3333_000000000001);
    pub const TABLE_GASTRO_G02: Uuid = Uuid::from_u128(0xaabb3333_3333_3333_3333_000000000002);
    pub const TABLE_GASTRO_G03: Uuid = Uuid::from_u128(0xaabb3333_3333_3333_3333_000000000003);
    pub const TABLE_GASTRO_G04: Uuid = Uuid::from_u128(0xaabb3333_3333_3333_3333_000000000004);
    pub const TABLE_GASTRO_B01: Uuid = Uuid::from_u128(0xaabb3333_3333_3333_3333_000000000005);
    pub const TABLE_GASTRO_B02: Uuid = Uuid::from_u128(0xaabb3333_3333_3333_3333_000000000006);
    pub const TABLE_GASTRO_VIP: Uuid = Uuid::from_u128(0xaabb3333_3333_3333_3333_000000000007);

    // Areas - GastroBar (Hybrid)
    pub const AREA_GASTRO_BAR: Uuid = Uuid::from_u128(0xccdd3333_3333_3333_3333_000000000001);
    pub const AREA_GASTRO_LOUNGE: Uuid = Uuid::from_u128(0xccdd3333_3333_3333_3333_000000000002);
    pub const AREA_GASTRO_TERRACO: Uuid = Uuid::from_u128(0xccdd3333_3333_3333_3333_000000000003);

    // Table Sessions
    pub const SESSION_ACTIVE: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000001);
    pub const SESSION_AWAITING: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000002);
    pub const SESSION_CLOSED: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000003);
    pub const SESSION_OLD: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000004);
    pub const SESSION_ANONYMOUS: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000005);
    // Dedicated sessions for isolated tests
    pub const SESSION_FOR_TRANSFER: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000010);
    pub const SESSION_FOR_STATUS: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000011);
    // Dedicated session for waiter tab creation test (no existing tabs)
    pub const SESSION_FOR_WAITER_TAB: Uuid =
        Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000012);
    // Dedicated session for unit tests (not modified by HTTP tests)
    pub const SESSION_UNIT_AWAITING: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000020);
    pub const SESSION_TOKEN_UNIT_AWAITING: &str = "unit_test_awaiting_token_xyz789";
    // Dedicated ACTIVE session for unit tests (not modified by HTTP tests)
    pub const SESSION_UNIT_ACTIVE: Uuid = Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000021);
    pub const SESSION_TOKEN_UNIT_ACTIVE: &str = "unit_test_active_token_abc123xyz";
    // Dedicated session for transfer/split item tests
    pub const SESSION_FOR_TAB_TRANSFER: Uuid =
        Uuid::from_u128(0xeeee1111_1111_1111_1111_000000000030);

    // Sessions - GastroBar (Hybrid - tenant 33333...)
    pub const SESSION_GASTRO_G01: Uuid = Uuid::from_u128(0xeeee3333_3333_3333_3333_000000000001);
    pub const SESSION_GASTRO_G02: Uuid = Uuid::from_u128(0xeeee3333_3333_3333_3333_000000000002);
    pub const SESSION_GASTRO_B01: Uuid = Uuid::from_u128(0xeeee3333_3333_3333_3333_000000000003);

    // Aliases for integration tests (Restaurant sessions)
    pub const SESSION_RESTAURANT_TABLE_1: Uuid = SESSION_ACTIVE;
    pub const SESSION_RESTAURANT_TABLE_2: Uuid = SESSION_AWAITING;

    // Aliases for integration tests (Hybrid sessions)
    pub const SESSION_HYBRID_TABLE_1: Uuid = SESSION_GASTRO_G01;

    // Table aliases for integration tests
    pub const TABLE_PUB_TABLE_1: Uuid = TABLE_PUB_01;
    pub const TABLE_PUB_TABLE_2: Uuid = TABLE_PUB_02;
    pub const TABLE_HYBRID_BAR_1: Uuid = TABLE_GASTRO_B01;

    pub const SESSION_TOKEN_ACTIVE: &str = "active_session_token_abc123def456";
    pub const SESSION_TOKEN_AWAITING: &str = "awaiting_session_token_ghi789jkl012";
    pub const SESSION_TOKEN_CLOSED: &str = "closed_session_token_mno345pqr678";
    pub const SESSION_TOKEN_OLD: &str = "old_session_token_expired_xyz999";
    pub const SESSION_TOKEN_INVALID: &str = "invalid_session_token_does_not_exist";

    // Tabs - Restaurant (session tabs)
    pub const TAB_OPEN_JOAO: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000001);
    pub const TAB_OPEN_MARIA: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000002);
    pub const TAB_AWAITING: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000003);
    pub const TAB_PAID: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000004);
    // Tabs - Pub (standalone tabs)
    pub const TAB_PUB_PATRICK: Uuid = Uuid::from_u128(0xffff2222_2222_2222_2222_000000000001);
    pub const TAB_PUB_SEAMUS: Uuid = Uuid::from_u128(0xffff2222_2222_2222_2222_000000000002);
    // Tabs - Dedicated for isolated tests
    pub const TAB_FOR_STATUS: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000010);
    pub const TAB_MERGE_TARGET: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000011);
    pub const TAB_MERGE_SOURCE: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000012);
    // Tabs - Dedicated ONLY for merge tests (complete isolation)
    pub const TAB_FOR_MERGE_TARGET: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000020);
    pub const TAB_FOR_MERGE_SOURCE: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000021);
    // Tabs - Dedicated for transfer-items and split-item tests
    pub const TAB_FOR_TRANSFER_SOURCE: Uuid =
        Uuid::from_u128(0xffff1111_1111_1111_1111_000000000030);
    pub const TAB_FOR_TRANSFER_TARGET: Uuid =
        Uuid::from_u128(0xffff1111_1111_1111_1111_000000000031);
    pub const TAB_FOR_SPLIT_ITEM: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000032);

    // Tabs - GastroBar Hybrid (session tabs - modo restaurante)
    pub const TAB_GASTRO_SESSION_G01: Uuid =
        Uuid::from_u128(0xffff3333_3333_3333_3333_000000000001);
    pub const TAB_GASTRO_SESSION_G02: Uuid =
        Uuid::from_u128(0xffff3333_3333_3333_3333_000000000002);
    pub const TAB_GASTRO_SESSION_B01: Uuid =
        Uuid::from_u128(0xffff3333_3333_3333_3333_000000000003);
    // Tabs - GastroBar Hybrid (standalone tabs - modo bar/noite)
    pub const TAB_GASTRO_STANDALONE_LOUNGE: Uuid =
        Uuid::from_u128(0xffff3333_3333_3333_3333_000000000004);
    pub const TAB_GASTRO_STANDALONE_BAR: Uuid =
        Uuid::from_u128(0xffff3333_3333_3333_3333_000000000005);
    pub const TAB_GASTRO_STANDALONE_PAID: Uuid =
        Uuid::from_u128(0xffff3333_3333_3333_3333_000000000006);

    // Orders - Restaurant
    pub const ORDER_CONFIRMED: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000001);
    pub const ORDER_PREPARING: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000002);
    pub const ORDER_READY: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000003);
    pub const ORDER_DELIVERED: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000004);
    pub const ORDER_CANCELLED: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000005);
    pub const ORDER_PENDING: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000006);
    // Orders - Dedicated for tests
    pub const ORDER_FOR_STATUS: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000010);
    pub const ORDER_FOR_CANCEL: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000011);
    // Orders - Dedicated for transfer/split tests
    pub const ORDER_FOR_TRANSFER: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000030);
    pub const ORDER_FOR_SPLIT: Uuid = Uuid::from_u128(0x0a111111_1111_1111_1111_000000000031);

    // Orders - Pub
    pub const ORDER_PUB_CONFIRMED: Uuid = Uuid::from_u128(0x0a222222_2222_2222_2222_000000000001);
    pub const ORDER_PUB_PREPARING: Uuid = Uuid::from_u128(0x0a222222_2222_2222_2222_000000000002);

    // Orders - GastroBar (Hybrid)
    pub const ORDER_GASTRO_SESSION: Uuid = Uuid::from_u128(0x0a333333_3333_3333_3333_000000000001);
    pub const ORDER_GASTRO_STANDALONE: Uuid =
        Uuid::from_u128(0x0a333333_3333_3333_3333_000000000002);

    // Order Items - Restaurant
    pub const ORDER_ITEM_BOLINHO: Uuid = Uuid::from_u128(0xb1111111_1111_1111_1111_000000000001);
    pub const ORDER_ITEM_FILE_MIGNON: Uuid =
        Uuid::from_u128(0xb1111111_1111_1111_1111_000000000002);
    pub const ORDER_ITEM_AGUA: Uuid = Uuid::from_u128(0xb1111111_1111_1111_1111_000000000003);
    pub const ORDER_ITEM_REFRIGERANTE: Uuid =
        Uuid::from_u128(0xb1111111_1111_1111_1111_000000000004);
    pub const ORDER_ITEM_SUCO: Uuid = Uuid::from_u128(0xb1111111_1111_1111_1111_000000000005);
    pub const ORDER_ITEM_SALMAO: Uuid = Uuid::from_u128(0xb1111111_1111_1111_1111_000000000006);
    // Order Items - Dedicated for tests
    pub const ORDER_ITEM_FOR_STATUS: Uuid = Uuid::from_u128(0xb1111111_1111_1111_1111_000000000010);
    pub const ORDER_ITEM_FOR_CANCEL: Uuid = Uuid::from_u128(0xb1111111_1111_1111_1111_000000000011);
    // Order Items - Dedicated for transfer/split tests
    pub const ORDER_ITEM_FOR_TRANSFER: Uuid =
        Uuid::from_u128(0xb1111111_1111_1111_1111_000000000030);
    pub const ORDER_ITEM_FOR_SPLIT: Uuid = Uuid::from_u128(0xb1111111_1111_1111_1111_000000000031);

    // Order Items - Pub
    pub const ORDER_ITEM_PUB_FISH: Uuid = Uuid::from_u128(0xb2222222_2222_2222_2222_000000000001);
    pub const ORDER_ITEM_PUB_GUINNESS: Uuid =
        Uuid::from_u128(0xb2222222_2222_2222_2222_000000000002);

    // Menu Item aliases for integration tests (these are actually menu_item_ids from fixtures)
    // In real scenarios, these would reference menu_items table, but for tests we use UUIDs directly
    pub const MENU_ITEM_BOLINHO: Uuid = Uuid::from_u128(0xdddd1111_1111_1111_1111_000000000001);
    pub const MENU_ITEM_PUB_GUINNESS: Uuid =
        Uuid::from_u128(0xdddd2222_2222_2222_2222_000000000001);

    // Test password (for all fixture users)
    pub const TEST_PASSWORD: &str = "Test@123";

    // Emails (devem corresponder aos valores em fixtures/003a_users.sql)
    pub const EMAIL_SUPER_ADMIN: &str = "admin@menudigital.com";
    pub const EMAIL_STAFF_ADMIN: &str = "staff@menudigital.com";
    pub const EMAIL_RESTAURANT_ADMIN: &str = "joao@bomsabor.com";
    pub const EMAIL_RESTAURANT_MANAGER: &str = "maria@bomsabor.com";
    pub const EMAIL_RESTAURANT_WAITER: &str = "pedro@bomsabor.com";
    pub const EMAIL_RESTAURANT_KITCHEN: &str = "cozinha@bomsabor.com";
    pub const EMAIL_RESTAURANT_CASHIER: &str = "caixa@bomsabor.com";
    pub const EMAIL_INACTIVE: &str = "inativo@bomsabor.com";
    pub const EMAIL_PUB_ADMIN: &str = "patrick@pubirlandes.com";
    pub const EMAIL_HYBRID_ADMIN: &str = "roberto@gastrobar.com";

    // Aliases for suspended tenant emails (for easier use)
    pub const EMAIL_SUSPENDED_ADMIN: &str = EMAIL_SUSPENDED_TENANT_ADMIN;
    pub const EMAIL_SUSPENDED_EMPLOYEE: &str = EMAIL_SUSPENDED_TENANT_EMPLOYEE;

    // Default password for all test users
    pub const DEFAULT_PASSWORD: &str = TEST_PASSWORD;

    // Personas (Restaurant)
    pub const PERSONA_WAITER: Uuid = Uuid::from_u128(0xdddd1111_1111_1111_1111_000000000001);
    pub const PERSONA_KITCHEN: Uuid = Uuid::from_u128(0xdddd1111_1111_1111_1111_000000000002);
    pub const PERSONA_BAR: Uuid = Uuid::from_u128(0xdddd1111_1111_1111_1111_000000000003);
    pub const PERSONA_CASHIER: Uuid = Uuid::from_u128(0xdddd1111_1111_1111_1111_000000000004);

    // Personas (Pub)
    pub const PERSONA_PUB_WAITER: Uuid = Uuid::from_u128(0xdddd2222_2222_2222_2222_000000000001);
    pub const PERSONA_PUB_BAR: Uuid = Uuid::from_u128(0xdddd2222_2222_2222_2222_000000000002);

    // Persona INATIVA - para testes de bloqueio de operações
    pub const PERSONA_INACTIVE: Uuid = Uuid::from_u128(0xdddd1111_1111_1111_1111_000000000099);

    // Invites
    pub const INVITE_PENDING: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000001);
    pub const INVITE_ACCEPTED: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000002);
    pub const INVITE_EXPIRED: Uuid = Uuid::from_u128(0xffff1111_1111_1111_1111_000000000003);

    // Invite tokens
    pub const INVITE_TOKEN_PENDING: &str = "pending_invite_token_abc123def456ghi789";
    pub const INVITE_TOKEN_EXPIRED: &str = "expired_invite_token_stu901vwx234yz5678";
    pub const INVITE_TOKEN_ACCEPTED: &str = "accepted_invite_token_jkl012mno345pqr678";

    // Employee users (have personas) - aliases for backward compatibility
    pub const USER_EMPLOYEE: Uuid = USER_RESTAURANT_EMPLOYEE_WAITER;

    // Tags - Restaurant (UUIDs: 0x + 32 hex chars)
    // tag11111-1111-1111-1111-000000000001 -> 0xfab11111_1111_1111_1111_000000000001
    pub const TAG_VEGANO: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000001);
    pub const TAG_VEGETARIANO: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000002);
    pub const TAG_SEM_GLUTEN: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000003);
    pub const TAG_PICANTE: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000004);
    pub const TAG_PROMOCAO: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000005);
    pub const TAG_NOVIDADE: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000006);
    pub const TAG_FAVORITO: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000007);
    pub const TAG_INATIVA: Uuid = Uuid::from_u128(0xfab11111_1111_1111_1111_000000000099);

    // Tags - Pub
    pub const TAG_PUB_ARTESANAL: Uuid = Uuid::from_u128(0xfab22222_2222_2222_2222_000000000001);
    pub const TAG_PUB_IMPORTADO: Uuid = Uuid::from_u128(0xfab22222_2222_2222_2222_000000000002);
    pub const TAG_PUB_PREMIUM: Uuid = Uuid::from_u128(0xfab22222_2222_2222_2222_000000000003);
    pub const TAG_PUB_HAPPY_HOUR: Uuid = Uuid::from_u128(0xfab22222_2222_2222_2222_000000000004);
    pub const TAG_PUB_DRINK_DO_DIA: Uuid = Uuid::from_u128(0xfab22222_2222_2222_2222_000000000005);

    // Categories - Restaurant
    pub const CATEGORY_ENTRADAS: Uuid = Uuid::from_u128(0xca111111_1111_1111_1111_000000000001);
    pub const CATEGORY_PRATOS_PRINCIPAIS: Uuid =
        Uuid::from_u128(0xca111111_1111_1111_1111_000000000002);
    pub const CATEGORY_SOBREMESAS: Uuid = Uuid::from_u128(0xca111111_1111_1111_1111_000000000003);
    pub const CATEGORY_BEBIDAS: Uuid = Uuid::from_u128(0xca111111_1111_1111_1111_000000000004);
    pub const CATEGORY_BEBIDAS_ALCOOLICAS: Uuid =
        Uuid::from_u128(0xca111111_1111_1111_1111_000000000005);

    // Categories - Pub
    pub const CATEGORY_PUB_PETISCOS: Uuid = Uuid::from_u128(0xca222222_2222_2222_2222_000000000001);
    pub const CATEGORY_PUB_CERVEJAS: Uuid = Uuid::from_u128(0xca222222_2222_2222_2222_000000000002);
    pub const CATEGORY_PUB_WHISKEYS: Uuid = Uuid::from_u128(0xca222222_2222_2222_2222_000000000003);
    pub const CATEGORY_PUB_DRINKS: Uuid = Uuid::from_u128(0xca222222_2222_2222_2222_000000000004);
    pub const CATEGORY_PUB_SEM_ALCOOL: Uuid =
        Uuid::from_u128(0xca222222_2222_2222_2222_000000000005);
    // Category INATIVA - para testes de bloqueio de operações
    pub const CATEGORY_INACTIVE: Uuid = Uuid::from_u128(0xca111111_1111_1111_1111_000000000099);

    // Menu Items - Restaurant (Entradas)
    pub const ITEM_BOLINHO_BACALHAU: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000001);
    pub const ITEM_CARPACCIO: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000002);
    pub const ITEM_BRUSCHETTA: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000003);

    // Menu Items - Restaurant (Pratos Principais)
    pub const ITEM_FILE_MIGNON: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000004);
    pub const ITEM_SALMAO: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000005);
    pub const ITEM_RISOTO: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000006);

    // Menu Items - Restaurant (Sobremesas)
    pub const ITEM_PETIT_GATEAU: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000007);
    pub const ITEM_CHEESECAKE: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000008);

    // Menu Items - Restaurant (Bebidas)
    pub const ITEM_AGUA: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000009);
    pub const ITEM_REFRIGERANTE: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000010);
    pub const ITEM_SUCO: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000011);

    // Menu Items - Restaurant (Bebidas Alcoólicas)
    pub const ITEM_CERVEJA: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000012);
    pub const ITEM_VINHO: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000013);

    // Menu Items - Pub (Petiscos)
    pub const ITEM_PUB_FISH_CHIPS: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000001);
    pub const ITEM_PUB_ONION_RINGS: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000002);
    pub const ITEM_PUB_CHICKEN_WINGS: Uuid =
        Uuid::from_u128(0x1a222222_2222_2222_2222_000000000003);

    // Menu Items - Pub (Cervejas)
    pub const ITEM_PUB_GUINNESS: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000004);
    pub const ITEM_PUB_KILKENNY: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000005);
    pub const ITEM_PUB_IPA: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000006);

    // Menu Items - Pub (Whiskeys)
    pub const ITEM_PUB_JAMESON: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000007);
    pub const ITEM_PUB_BUSHMILLS: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000008);
    pub const ITEM_PUB_REDBREAST: Uuid = Uuid::from_u128(0x1a222222_2222_2222_2222_000000000009);

    // Menu Items INATIVOS/INDISPONÍVEIS - para testes de bloqueio de operações
    // Item indisponível (is_available = false) - temporariamente sem estoque
    pub const ITEM_UNAVAILABLE: Uuid = Uuid::from_u128(0x1a111111_1111_1111_1111_000000000098);
    // Item em categoria inativa - item ativo mas categoria desativada
    pub const ITEM_IN_INACTIVE_CATEGORY: Uuid =
        Uuid::from_u128(0x1a111111_1111_1111_1111_000000000099);

    // ========================================================================
    // KDS Stations
    // ========================================================================

    // KDS Stations - Restaurant
    pub const KDS_STATION_KITCHEN: Uuid = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000001);
    pub const KDS_STATION_BAR: Uuid = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000002);
    pub const KDS_STATION_EXPEDITION: Uuid =
        Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000003);
    pub const KDS_STATION_INACTIVE: Uuid = Uuid::from_u128(0xaaaa0001_0001_0001_0001_000000000099);

    // KDS Stations - Pub
    pub const KDS_STATION_PUB_KITCHEN: Uuid =
        Uuid::from_u128(0xaaaa0002_0002_0002_0002_000000000001);
    pub const KDS_STATION_PUB_BAR: Uuid = Uuid::from_u128(0xaaaa0002_0002_0002_0002_000000000002);

    // KDS Stations - Hybrid
    pub const KDS_STATION_HYBRID_KITCHEN: Uuid =
        Uuid::from_u128(0xaaaa0003_0003_0003_0003_000000000001);

    // ========================================================================
    // Print Jobs
    // ========================================================================

    // Print Jobs - Restaurant
    pub const PRINT_JOB_PENDING: Uuid = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000001);
    pub const PRINT_JOB_PRINTING: Uuid = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000002);
    pub const PRINT_JOB_PRINTED: Uuid = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000003);
    pub const PRINT_JOB_FAILED: Uuid = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000004);

    // Print Jobs - Pub
    pub const PRINT_JOB_PUB_PENDING: Uuid = Uuid::from_u128(0xbbbb0002_0002_0002_0002_000000000001);
    pub const PRINT_JOB_PUB_PRINTED: Uuid = Uuid::from_u128(0xbbbb0002_0002_0002_0002_000000000002);

    // Print Jobs - Dedicated for tests
    pub const PRINT_JOB_FOR_STATUS: Uuid = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000010);
    pub const PRINT_JOB_FOR_RETRY: Uuid = Uuid::from_u128(0xbbbb0001_0001_0001_0001_000000000011);
}

// ============================================================================
// HTTP Test Infrastructure
// ============================================================================

use menudigital_backend::config::Config;
use menudigital_backend::routes::{AppState, api_routes};

/// Test application wrapper for HTTP testing
pub struct TestApp {
    pub router: Router,
    pub pool: PgPool,
}

impl TestApp {
    /// Create a new test app with database connection
    pub async fn new() -> Self {
        let pool = setup_test_db().await;

        let config = Config {
            database_url: std::env::var("DATABASE_URL").unwrap(),
            jwt_secret: "test_secret_key_for_testing_only_32chars!".to_string(),
            jwt_access_expires_in: 900,
            jwt_refresh_expires_in: 604800,
            storage_path: "./test_storage".to_string(),
            host: "127.0.0.1".to_string(),
            port: 3001,
        };

        let app_state = AppState::new(pool.clone(), config);

        let router = Router::new()
            .nest("/api/v1", api_routes(app_state.idempotency_cache.clone()))
            .with_state(app_state);

        Self { router, pool }
    }

    /// Make a request and return response
    pub async fn request(&self, request: Request<Body>) -> TestResponse {
        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .expect("Failed to execute request");

        let status = response.status();
        let headers = response.headers().clone();
        let body = response.into_body();
        let bytes = body
            .collect()
            .await
            .expect("Failed to read body")
            .to_bytes();
        let body_str = String::from_utf8_lossy(&bytes).to_string();

        TestResponse {
            status,
            headers,
            body: body_str,
        }
    }

    /// POST JSON request
    pub async fn post_json(&self, uri: &str, body: Value) -> TestResponse {
        let request = Request::builder()
            .method(Method::POST)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();

        self.request(request).await
    }

    /// POST JSON with auth cookie
    pub async fn post_json_with_auth(&self, uri: &str, body: Value, token: &str) -> TestResponse {
        let request = Request::builder()
            .method(Method::POST)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, format!("access_token={}", token))
            .body(Body::from(body.to_string()))
            .unwrap();

        self.request(request).await
    }

    /// GET request with auth cookie
    pub async fn get_with_auth(&self, uri: &str, token: &str) -> TestResponse {
        let request = Request::builder()
            .method(Method::GET)
            .uri(uri)
            .header(header::COOKIE, format!("access_token={}", token))
            .body(Body::empty())
            .unwrap();

        self.request(request).await
    }

    /// GET request without auth
    pub async fn get(&self, uri: &str) -> TestResponse {
        let request = Request::builder()
            .method(Method::GET)
            .uri(uri)
            .body(Body::empty())
            .unwrap();

        self.request(request).await
    }

    /// PUT JSON with auth cookie
    pub async fn put_json_with_auth(&self, uri: &str, body: Value, token: &str) -> TestResponse {
        let request = Request::builder()
            .method(Method::PUT)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, format!("access_token={}", token))
            .body(Body::from(body.to_string()))
            .unwrap();

        self.request(request).await
    }

    /// DELETE request with auth cookie
    pub async fn delete_with_auth(&self, uri: &str, token: &str) -> TestResponse {
        let request = Request::builder()
            .method(Method::DELETE)
            .uri(uri)
            .header(header::COOKIE, format!("access_token={}", token))
            .body(Body::empty())
            .unwrap();

        self.request(request).await
    }

    /// DELETE JSON with auth cookie
    pub async fn delete_json_with_auth(&self, uri: &str, body: Value, token: &str) -> TestResponse {
        let request = Request::builder()
            .method(Method::DELETE)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, format!("access_token={}", token))
            .body(Body::from(body.to_string()))
            .unwrap();

        self.request(request).await
    }

    /// PATCH JSON with auth cookie
    pub async fn patch_json_with_auth(&self, uri: &str, body: Value, token: &str) -> TestResponse {
        let request = Request::builder()
            .method(Method::PATCH)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, format!("access_token={}", token))
            .body(Body::from(body.to_string()))
            .unwrap();

        self.request(request).await
    }

    /// Login and get access token
    pub async fn login(&self, email: &str, password: &str) -> Option<String> {
        let response = self
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": email,
                    "password": password
                }),
            )
            .await;

        if response.status != StatusCode::OK {
            return None;
        }

        response.get_cookie("access_token")
    }

    /// Login with fixture user and get access token
    pub async fn login_as_restaurant_admin(&self) -> String {
        self.login(fixtures::EMAIL_RESTAURANT_ADMIN, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as restaurant admin")
    }

    /// Login as pub admin
    pub async fn login_as_pub_admin(&self) -> String {
        self.login(fixtures::EMAIL_PUB_ADMIN, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as pub admin")
    }

    /// Login as hybrid (gastrobar) admin
    pub async fn login_as_hybrid_admin(&self) -> String {
        self.login(fixtures::EMAIL_HYBRID_ADMIN, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as hybrid admin")
    }

    /// Login as super admin
    pub async fn login_as_super_admin(&self) -> String {
        self.login(fixtures::EMAIL_SUPER_ADMIN, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as super admin")
    }

    /// Login as restaurant manager
    pub async fn login_as_restaurant_manager(&self) -> String {
        self.login(fixtures::EMAIL_RESTAURANT_MANAGER, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as restaurant manager")
    }

    /// Login as restaurant waiter (employee)
    pub async fn login_as_restaurant_waiter(&self) -> String {
        self.login(fixtures::EMAIL_RESTAURANT_WAITER, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as restaurant waiter")
    }

    /// Login as restaurant kitchen staff (employee)
    pub async fn login_as_restaurant_kitchen(&self) -> String {
        self.login(fixtures::EMAIL_RESTAURANT_KITCHEN, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as restaurant kitchen")
    }

    /// Login as restaurant cashier (employee)
    pub async fn login_as_restaurant_cashier(&self) -> String {
        self.login(fixtures::EMAIL_RESTAURANT_CASHIER, fixtures::TEST_PASSWORD)
            .await
            .expect("Failed to login as restaurant cashier")
    }

    /// Login as suspended tenant admin (tenant está suspenso, usuário ativo)
    /// tenant_admin PODE acessar mesmo com tenant suspenso (ver relatórios, situação da conta)
    pub async fn login_as_suspended_tenant_admin(&self) -> String {
        self.login(
            fixtures::EMAIL_SUSPENDED_TENANT_ADMIN,
            fixtures::TEST_PASSWORD,
        )
        .await
        .expect("Failed to login as suspended tenant admin")
    }

    /// Login as suspended tenant employee (tenant está suspenso, usuário ativo)
    /// Funcionários NÃO podem acessar com tenant suspenso - retorna 404
    pub async fn login_as_suspended_tenant_employee(&self) -> String {
        self.login(
            fixtures::EMAIL_SUSPENDED_TENANT_EMPLOYEE,
            fixtures::TEST_PASSWORD,
        )
        .await
        .expect("Failed to login as suspended tenant employee")
    }
}

/// Response wrapper for easier assertions
#[derive(Debug)]
pub struct TestResponse {
    pub status: StatusCode,
    pub headers: axum::http::HeaderMap,
    pub body: String,
}

impl TestResponse {
    /// Parse body as JSON
    pub fn json<T: DeserializeOwned>(&self) -> T {
        serde_json::from_str(&self.body).expect("Failed to parse JSON body")
    }

    /// Parse body as generic JSON Value
    pub fn json_value(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }

    /// Get a cookie value from Set-Cookie header
    pub fn get_cookie(&self, name: &str) -> Option<String> {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .find_map(|cookie| {
                let cookie_str = cookie.to_str().ok()?;
                if cookie_str.starts_with(&format!("{}=", name)) {
                    let value = cookie_str
                        .split(';')
                        .next()?
                        .strip_prefix(&format!("{}=", name))?;
                    Some(value.to_string())
                } else {
                    None
                }
            })
    }

    /// Assert status is OK (200)
    pub fn assert_ok(&self) {
        assert_eq!(
            self.status,
            StatusCode::OK,
            "Expected 200 OK, got {}: {}",
            self.status,
            self.body
        );
    }

    /// Assert status is CREATED (201)
    pub fn assert_created(&self) {
        assert_eq!(
            self.status,
            StatusCode::CREATED,
            "Expected 201 CREATED, got {}: {}",
            self.status,
            self.body
        );
    }

    /// Assert status is UNAUTHORIZED (401)
    pub fn assert_unauthorized(&self) {
        assert_eq!(
            self.status,
            StatusCode::UNAUTHORIZED,
            "Expected 401 UNAUTHORIZED, got {}: {}",
            self.status,
            self.body
        );
    }

    /// Assert status is FORBIDDEN (403)
    pub fn assert_forbidden(&self) {
        assert_eq!(
            self.status,
            StatusCode::FORBIDDEN,
            "Expected 403 FORBIDDEN, got {}: {}",
            self.status,
            self.body
        );
    }

    /// Assert status is NOT_FOUND (404)
    pub fn assert_not_found(&self) {
        assert_eq!(
            self.status,
            StatusCode::NOT_FOUND,
            "Expected 404 NOT_FOUND, got {}: {}",
            self.status,
            self.body
        );
    }

    /// Assert status is BAD_REQUEST (400)
    pub fn assert_bad_request(&self) {
        assert_eq!(
            self.status,
            StatusCode::BAD_REQUEST,
            "Expected 400 BAD_REQUEST, got {}: {}",
            self.status,
            self.body
        );
    }
}
