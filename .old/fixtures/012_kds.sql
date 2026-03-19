-- Fixture: KDS Stations e Print Jobs
--
-- Cenários de teste:
-- 1. KDS Stations para kitchen, bar, expedition
-- 2. Print Jobs com diferentes status
-- 3. Multi-tenant: KDS separados por tenant
-- 4. Category filters para estações específicas
--
-- Nota: Usa INSERT ... ON CONFLICT para permitir execução múltipla

-- ============================================================================
-- KDS STATIONS DO RESTAURANTE BOM SABOR (tenant 11111...)
-- ============================================================================

-- KDS Station - Cozinha Principal
INSERT INTO kds_stations (
    id, tenant_id, unit_id, name, type,
    category_filter, warning_minutes, critical_minutes, is_active
)
VALUES (
    'aaaa0001-0001-0001-0001-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Cozinha Principal',
    'kitchen',
    ARRAY['ca111111-1111-1111-1111-000000000001'::uuid, 'ca111111-1111-1111-1111-000000000002'::uuid],
    10,
    20,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    type = EXCLUDED.type,
    category_filter = EXCLUDED.category_filter,
    warning_minutes = EXCLUDED.warning_minutes,
    critical_minutes = EXCLUDED.critical_minutes,
    is_active = EXCLUDED.is_active;

-- KDS Station - Bar
INSERT INTO kds_stations (
    id, tenant_id, unit_id, name, type,
    category_filter, warning_minutes, critical_minutes, is_active
)
VALUES (
    'aaaa0001-0001-0001-0001-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Bar',
    'bar',
    ARRAY['ca111111-1111-1111-1111-000000000004'::uuid, 'ca111111-1111-1111-1111-000000000005'::uuid],
    5,
    10,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    type = EXCLUDED.type,
    category_filter = EXCLUDED.category_filter,
    warning_minutes = EXCLUDED.warning_minutes,
    critical_minutes = EXCLUDED.critical_minutes,
    is_active = EXCLUDED.is_active;

-- KDS Station - Expedição (recebe todos os pedidos prontos)
INSERT INTO kds_stations (
    id, tenant_id, unit_id, name, type,
    category_filter, warning_minutes, critical_minutes, is_active
)
VALUES (
    'aaaa0001-0001-0001-0001-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Expedição',
    'expedition',
    NULL,
    3,
    5,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    type = EXCLUDED.type,
    category_filter = EXCLUDED.category_filter,
    warning_minutes = EXCLUDED.warning_minutes,
    critical_minutes = EXCLUDED.critical_minutes,
    is_active = EXCLUDED.is_active;

-- KDS Station - INATIVA para testes
INSERT INTO kds_stations (
    id, tenant_id, unit_id, name, type,
    category_filter, warning_minutes, critical_minutes, is_active
)
VALUES (
    'aaaa0001-0001-0001-0001-000000000099',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'Estação Desativada',
    'general',
    NULL,
    15,
    25,
    false
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    type = EXCLUDED.type,
    category_filter = EXCLUDED.category_filter,
    warning_minutes = EXCLUDED.warning_minutes,
    critical_minutes = EXCLUDED.critical_minutes,
    is_active = EXCLUDED.is_active;

-- ============================================================================
-- KDS STATIONS DO PUB IRLANDÊS (tenant 22222...)
-- ============================================================================

-- KDS Station - Cozinha Pub
INSERT INTO kds_stations (
    id, tenant_id, unit_id, name, type,
    category_filter, warning_minutes, critical_minutes, is_active
)
VALUES (
    'aaaa0002-0002-0002-0002-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'Kitchen',
    'kitchen',
    ARRAY['ca222222-2222-2222-2222-000000000001'::uuid],
    15,
    25,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    type = EXCLUDED.type,
    category_filter = EXCLUDED.category_filter,
    warning_minutes = EXCLUDED.warning_minutes,
    critical_minutes = EXCLUDED.critical_minutes,
    is_active = EXCLUDED.is_active;

-- KDS Station - Bar Pub
INSERT INTO kds_stations (
    id, tenant_id, unit_id, name, type,
    category_filter, warning_minutes, critical_minutes, is_active
)
VALUES (
    'aaaa0002-0002-0002-0002-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'Bar Counter',
    'bar',
    ARRAY['ca222222-2222-2222-2222-000000000002'::uuid, 'ca222222-2222-2222-2222-000000000003'::uuid, 'ca222222-2222-2222-2222-000000000004'::uuid],
    3,
    8,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    type = EXCLUDED.type,
    category_filter = EXCLUDED.category_filter,
    warning_minutes = EXCLUDED.warning_minutes,
    critical_minutes = EXCLUDED.critical_minutes,
    is_active = EXCLUDED.is_active;

-- ============================================================================
-- KDS STATIONS DO GASTROBAR (tenant 33333... - híbrido)
-- ============================================================================

-- KDS Station - Cozinha GastroBar
INSERT INTO kds_stations (
    id, tenant_id, unit_id, name, type,
    category_filter, warning_minutes, critical_minutes, is_active
)
VALUES (
    'aaaa0003-0003-0003-0003-000000000001',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'Cozinha GastroBar',
    'kitchen',
    NULL,
    12,
    20,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    type = EXCLUDED.type,
    category_filter = EXCLUDED.category_filter,
    warning_minutes = EXCLUDED.warning_minutes,
    critical_minutes = EXCLUDED.critical_minutes,
    is_active = EXCLUDED.is_active;

-- ============================================================================
-- PRINT JOBS DO RESTAURANTE BOM SABOR (tenant 11111...)
-- ============================================================================

-- Print Job - PENDING
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message
)
VALUES (
    'bbbb0001-0001-0001-0001-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    '0a111111-1111-1111-1111-000000000001',
    'ffff1111-1111-1111-1111-000000000001',
    'Impressora Cozinha',
    '--- PEDIDO #901 ---\nMesa: 01\nCliente: João Silva\n\n1x Bolinho de Bacalhau\n1x Filé Mignon (Sem cebola)\n\n-------------------',
    'pending',
    0,
    NULL
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = EXCLUDED.status,
    attempts = EXCLUDED.attempts,
    error_message = EXCLUDED.error_message;

-- Print Job - PRINTING
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message
)
VALUES (
    'bbbb0001-0001-0001-0001-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    '0a111111-1111-1111-1111-000000000002',
    'ffff1111-1111-1111-1111-000000000001',
    'Impressora Bar',
    '--- PEDIDO #902 ---\nMesa: 01\nCliente: João Silva\n\n1x Água Mineral\n1x Refrigerante (Coca-Cola)\n1x Suco Natural (Laranja)\n\n-------------------',
    'printing',
    1,
    NULL
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = EXCLUDED.status,
    attempts = EXCLUDED.attempts,
    error_message = EXCLUDED.error_message;

-- Print Job - PRINTED
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message, printed_at
)
VALUES (
    'bbbb0001-0001-0001-0001-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    '0a111111-1111-1111-1111-000000000003',
    'ffff1111-1111-1111-1111-000000000002',
    'Impressora Cozinha',
    '--- PEDIDO #903 ---\nMesa: 01\nCliente: Maria Santos\n\n1x Salmão Grelhado (Ponto médio)\n\n-------------------',
    'printed',
    1,
    NULL,
    NOW() - INTERVAL '19 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = EXCLUDED.status,
    attempts = EXCLUDED.attempts,
    error_message = EXCLUDED.error_message,
    printed_at = EXCLUDED.printed_at;

-- Print Job - FAILED
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message
)
VALUES (
    'bbbb0001-0001-0001-0001-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    '0a111111-1111-1111-1111-000000000004',
    'ffff1111-1111-1111-1111-000000000003',
    'Impressora Cozinha',
    '--- PEDIDO #904 ---\nMesa: 02\nCliente: Pedro Oliveira\n\n2x Filé Mignon\n\n-------------------',
    'failed',
    3,
    'Connection timeout: Printer offline'
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = EXCLUDED.status,
    attempts = EXCLUDED.attempts,
    error_message = EXCLUDED.error_message;

-- ============================================================================
-- PRINT JOBS DO PUB IRLANDÊS (tenant 22222...)
-- ============================================================================

-- Print Job - PENDING (Pub)
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message
)
VALUES (
    'bbbb0002-0002-0002-0002-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    '0a222222-2222-2222-2222-000000000001',
    'ffff2222-2222-2222-2222-000000000001',
    'Kitchen Printer',
    '--- ORDER #901 ---\nTab: 0001\nCustomer: Patrick Murphy\n\n1x Fish & Chips (Extra vinagre)\n\n-------------------',
    'pending',
    0,
    NULL
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = EXCLUDED.status,
    attempts = EXCLUDED.attempts,
    error_message = EXCLUDED.error_message;

-- Print Job - PRINTED (Pub)
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message, printed_at
)
VALUES (
    'bbbb0002-0002-0002-0002-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    '0a222222-2222-2222-2222-000000000001',
    'ffff2222-2222-2222-2222-000000000001',
    'Bar Printer',
    '--- ORDER #901 ---\nTab: 0001\nCustomer: Patrick Murphy\n\n1x Guinness\n\n-------------------',
    'printed',
    1,
    NULL,
    NOW() - INTERVAL '24 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = EXCLUDED.status,
    attempts = EXCLUDED.attempts,
    error_message = EXCLUDED.error_message,
    printed_at = EXCLUDED.printed_at;

-- ============================================================================
-- PRINT JOBS DEDICADOS PARA TESTES
-- ============================================================================

-- Print Job para teste de STATUS UPDATE
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message
)
VALUES (
    'bbbb0001-0001-0001-0001-000000000010',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    '0a111111-1111-1111-1111-000000000010',
    'ffff1111-1111-1111-1111-000000000010',
    'Test Printer',
    '--- TEST ORDER ---\nPrint job for status update test\n-------------------',
    'pending',
    0,
    NULL
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = 'pending',
    attempts = 0,
    error_message = NULL;

-- Print Job para teste de RETRY
INSERT INTO print_jobs (
    id, tenant_id, unit_id, order_id, tab_id,
    printer_name, content, status, attempts, error_message
)
VALUES (
    'bbbb0001-0001-0001-0001-000000000011',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    '0a111111-1111-1111-1111-000000000011',
    'ffff1111-1111-1111-1111-000000000010',
    'Test Printer',
    '--- TEST ORDER ---\nPrint job for retry test\n-------------------',
    'failed',
    2,
    'Paper jam'
)
ON CONFLICT (id) DO UPDATE SET
    printer_name = EXCLUDED.printer_name,
    content = EXCLUDED.content,
    status = 'failed',
    attempts = 2,
    error_message = 'Paper jam';
