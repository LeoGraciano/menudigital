-- Fixture: Usuarios de teste
-- Uso: Usuarios para desenvolvimento e testes
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- Senha padrao para todos: "Test@123" (hash gerado com Argon2id default)
-- Hash: $argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U
--
-- UUIDs fixos para referencia nos testes:
-- - USER_PLATFORM_ADMIN: 00000000-0000-0000-0000-000000000001
-- - USER_RESTAURANT_ADMIN: 11111111-0000-0000-0000-000000000001
-- - USER_PUB_ADMIN: 22222222-0000-0000-0000-000000000001

-- ============================================================================
-- Platform Admin (sem tenant - nivel plataforma)
-- Time interno da MenuDigital: suporte, onboarding, operações.
-- Gerencia tenants e unidades, sem bypass de regras de tenant.
-- Para acessar dados de um tenant especifico, use o tenant_admin da company.
-- ============================================================================
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    NULL,
    NULL,
    'Platform Admin',
    'admin@menudigital.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-0000',
    'platform_admin',
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- Usuarios de tenant SUSPENSO (para testar comportamento de acesso)
-- IMPORTANTE: Usuários estão ativos (is_active=true) mas TENANT está suspenso
-- - tenant_admin: PODE acessar (ver relatórios, situação da conta)
-- - employee/waiter/etc: NÃO pode acessar (funcionários operacionais)
-- ============================================================================

-- Admin do tenant suspenso - PODE acessar mesmo com tenant suspenso
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active)
VALUES (
    '99999999-0000-0000-0000-000000000001',
    '99999999-9999-9999-9999-999999999999',
    NULL,
    'Admin Tenant Suspenso',
    'admin@suspenso.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 90000-0001',
    'tenant_admin',
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Funcionário do tenant suspenso - NÃO pode acessar (operacional)
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active)
VALUES (
    '99999999-0000-0000-0000-000000000002',
    '99999999-9999-9999-9999-999999999999',
    NULL,
    'Funcionario Tenant Suspenso',
    'funcionario@suspenso.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 90000-0002',
    'employee',
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Platform Admin secundario (suporte)
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active)
VALUES (
    '00000000-0000-0000-0000-000000000002',
    NULL,
    NULL,
    'Platform Support',
    'suporte@menudigital.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-0001',
    'platform_admin',
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- Usuarios do Restaurante Bom Sabor
-- ============================================================================

-- Admin do Restaurante
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active)
VALUES (
    '11111111-0000-0000-0000-000000000001',
    '11111111-1111-1111-1111-111111111111',
    NULL,
    'Joao Silva',
    'joao@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-1111',
    'tenant_admin',
    '{"can_view_reports": true, "can_manage_menu": true, "can_manage_users": true, "can_manage_billing": true}'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Tenant Staff do Restaurante (suporte administrativo)
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active, created_by)
VALUES (
    '11111111-0000-0000-0000-000000000007',
    '11111111-1111-1111-1111-111111111111',
    NULL,
    'Sofia Ramos',
    'sofia@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-7777',
    'tenant_staff',
    true,
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Gerente da unidade Centro
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '11111111-0000-0000-0000-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Maria Santos',
    'maria@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-2222',
    'manager',
    '{"can_view_reports": true, "can_manage_menu": true, "can_manage_orders": true, "restricted_to_unit": true}'::jsonb,
    true,
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Employee unidade Centro (persona: waiter) - Pedro
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '11111111-0000-0000-0000-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Pedro Oliveira',
    'pedro@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-3333',
    'employee',
    '{"can_manage_orders": true, "can_view_tables": true, "restricted_to_unit": true}'::jsonb,
    true,
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Employee unidade Centro (persona: kitchen) - Ana
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '11111111-0000-0000-0000-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Ana Costa',
    'cozinha@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-4444',
    'employee',
    '{"can_access_kds": true, "can_update_order_status": true, "restricted_to_unit": true}'::jsonb,
    true,
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Employee unidade Centro (persona: cashier) - Carlos
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '11111111-0000-0000-0000-000000000005',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Carlos Ferreira',
    'caixa@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-5555',
    'employee',
    '{"can_manage_payments": true, "can_view_orders": true, "restricted_to_unit": true}'::jsonb,
    true,
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Gerente unidade Shopping
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '11111111-0000-0000-0000-000000000006',
    '11111111-1111-1111-1111-111111111111',
    'aaaa2222-2222-2222-2222-222222222222',
    'Lucia Martins',
    'lucia@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-6666',
    'manager',
    '{"can_view_reports": true, "can_manage_menu": true, "can_manage_orders": true, "restricted_to_unit": true}'::jsonb,
    true,
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- Usuarios do Pub Irlandes
-- ============================================================================

-- Admin do Pub
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active)
VALUES (
    '22222222-0000-0000-0000-000000000001',
    '22222222-2222-2222-2222-222222222222',
    NULL,
    'Patrick Murphy',
    'patrick@pubirlandes.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 98888-1111',
    'tenant_admin',
    '{"can_view_reports": true, "can_manage_menu": true, "can_manage_users": true, "can_manage_billing": true}'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Tenant Staff do Pub (suporte administrativo)
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active, created_by)
VALUES (
    '22222222-0000-0000-0000-000000000005',
    '22222222-2222-2222-2222-222222222222',
    NULL,
    'Siobhan Kelly',
    'staff@pubirlandes.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 98888-5555',
    'tenant_staff',
    true,
    '22222222-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Employee do Pub (persona: reception) - Carla
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '22222222-0000-0000-0000-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'Carla Mendes',
    'recepcao@pubirlandes.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 98888-2222',
    'employee',
    '{"can_manage_tabs": true, "can_capture_photos": true, "can_close_tabs": true, "restricted_to_unit": true}'::jsonb,
    true,
    '22222222-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Employee do Pub (persona: waiter) - Bruno
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '22222222-0000-0000-0000-000000000003',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'Bruno Almeida',
    'bruno@pubirlandes.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 98888-3333',
    'employee',
    '{"can_manage_orders": true, "can_view_tabs": true, "can_view_areas": true, "restricted_to_unit": true}'::jsonb,
    true,
    '22222222-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Employee do Pub (persona: cashier) - Fernanda
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active, created_by)
VALUES (
    '22222222-0000-0000-0000-000000000004',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'Fernanda Lima',
    'caixa@pubirlandes.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 98888-4444',
    'employee',
    '{"can_manage_payments": true, "can_close_tabs": true, "can_view_orders": true, "restricted_to_unit": true}'::jsonb,
    true,
    '22222222-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- Usuarios do GastroBar (hibrido)
-- ============================================================================

-- Admin do GastroBar
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, permissions, is_active)
VALUES (
    '33333333-0000-0000-0000-000000000001',
    '33333333-3333-3333-3333-333333333333',
    NULL,
    'Roberto Gomes',
    'roberto@gastrobar.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 97777-1111',
    'tenant_admin',
    '{"can_view_reports": true, "can_manage_menu": true, "can_manage_users": true, "can_manage_billing": true}'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- Usuario inativo para testes
-- ============================================================================
INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active, created_by)
VALUES (
    '11111111-0000-0000-0000-000000000099',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Usuario Inativo',
    'inativo@bomsabor.com',
    '$argon2id$v=19$m=19456,t=2,p=1$XSmM+0bdacXFftegbh9jEg$6InDbHbohoQ9i7ukmG/LPxYATWDWKF5YUus4nAgBQ2U',
    '(11) 99999-9999',
    'employee',
    false,
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    email = EXCLUDED.email,
    password_hash = EXCLUDED.password_hash,
    phone = EXCLUDED.phone,
    role = EXCLUDED.role,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();
