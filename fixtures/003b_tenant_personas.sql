-- Fixture: Personas de teste
-- Uso: Personas para os tenants de desenvolvimento e testes
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- UUIDs fixos para referencia nos testes:
-- - PERSONA_WAITER: dddd1111-1111-1111-1111-000000000001
-- - PERSONA_KITCHEN: dddd1111-1111-1111-1111-000000000002
-- - PERSONA_BAR: dddd1111-1111-1111-1111-000000000003
-- - PERSONA_CASHIER: dddd1111-1111-1111-1111-000000000004

-- ============================================================================
-- Personas do Restaurante Bom Sabor
-- ============================================================================

-- Garcom
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd1111-1111-1111-1111-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'waiter',
    'Garcom',
    'Atendente de mesas',
    '["orders:create", "orders:view", "tables:view"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Cozinha
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd1111-1111-1111-1111-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'kitchen',
    'Cozinha',
    'Preparacao de alimentos',
    '["orders:view", "orders:update_status", "kds:view"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Bar
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd1111-1111-1111-1111-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'bar',
    'Bar',
    'Preparacao de bebidas',
    '["orders:view", "orders:update_status", "kds:view"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Caixa
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd1111-1111-1111-1111-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'cashier',
    'Caixa',
    'Operador de caixa',
    '["orders:view", "payments:create", "payments:view", "tabs:close"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Recepcao
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd1111-1111-1111-1111-000000000005',
    '11111111-1111-1111-1111-111111111111',
    'reception',
    'Recepcao',
    'Recepcao de clientes',
    '["tabs:create", "tabs:view", "tables:view", "tables:update_status"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Expedidor
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd1111-1111-1111-1111-000000000006',
    '11111111-1111-1111-1111-111111111111',
    'expeditor',
    'Expedidor',
    'Controle de saida de pedidos',
    '["orders:view", "orders:update_status", "kds:view"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- Personas do Pub Irlandes
-- ============================================================================

-- Garcom
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd2222-2222-2222-2222-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'waiter',
    'Atendente',
    'Atendente do pub',
    '["orders:create", "orders:view", "tabs:view", "areas:view"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Bar
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd2222-2222-2222-2222-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'bar',
    'Barman',
    'Preparacao de drinks',
    '["orders:view", "orders:update_status", "kds:view"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Caixa
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd2222-2222-2222-2222-000000000003',
    '22222222-2222-2222-2222-222222222222',
    'cashier',
    'Caixa',
    'Operador de caixa',
    '["orders:view", "payments:create", "payments:view", "tabs:close"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Recepcao
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd2222-2222-2222-2222-000000000004',
    '22222222-2222-2222-2222-222222222222',
    'reception',
    'Recepcao',
    'Recepcao e controle de comandas',
    '["tabs:create", "tabs:view", "tabs:photo", "areas:view"]'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- Personas INATIVAS para testes
-- ============================================================================

-- Persona inativa do Restaurante (para testes de inactive_state)
INSERT INTO tenant_personas (id, tenant_id, name, display_name, description, permissions, is_active)
VALUES (
    'dddd1111-1111-1111-1111-000000000099',
    '11111111-1111-1111-1111-111111111111',
    'inactive_persona',
    'Persona Inativa',
    'Persona desativada para testes',
    '["test:permission"]'::jsonb,
    false
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    permissions = EXCLUDED.permissions,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();
