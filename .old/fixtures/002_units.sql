-- Fixture: Unidades de teste
-- Uso: Unidades/filiais para cada tenant
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- UUIDs fixos para referencia nos testes:
-- - UNIT_RESTAURANT_CENTRO: aaaa1111-1111-1111-1111-111111111111
-- - UNIT_RESTAURANT_SHOPPING: aaaa2222-2222-2222-2222-222222222222
-- - UNIT_PUB: bbbb1111-1111-1111-1111-111111111111
-- - UNIT_HYBRID: cccc1111-1111-1111-1111-111111111111

-- Unidades do Restaurante Bom Sabor (tenant: 11111111-1111-1111-1111-111111111111)
INSERT INTO units (id, tenant_id, name, full_address, city, state, zip_code, phone, operating_hours, settings, is_active)
VALUES (
    'aaaa1111-1111-1111-1111-111111111111',
    '11111111-1111-1111-1111-111111111111',
    'Centro',
    'Rua das Flores, 123 - Centro',
    'Sao Paulo',
    'SP',
    '01310-100',
    '(11) 3333-4444',
    '{
        "monday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "tuesday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "wednesday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "thursday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "friday": {"open": "11:00", "close": "00:00", "is_closed": false},
        "saturday": {"open": "11:00", "close": "00:00", "is_closed": false},
        "sunday": {"open": "11:00", "close": "22:00", "is_closed": false}
    }'::jsonb,
    '{
        "tables_count": 20,
        "default_prep_time_minutes": 25,
        "allow_reservations": true
    }'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    full_address = EXCLUDED.full_address,
    city = EXCLUDED.city,
    state = EXCLUDED.state,
    zip_code = EXCLUDED.zip_code,
    phone = EXCLUDED.phone,
    operating_hours = EXCLUDED.operating_hours,
    settings = EXCLUDED.settings,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

INSERT INTO units (id, tenant_id, name, full_address, city, state, zip_code, phone, operating_hours, settings, is_active)
VALUES (
    'aaaa2222-2222-2222-2222-222222222222',
    '11111111-1111-1111-1111-111111111111',
    'Shopping',
    'Av. Paulista, 1000 - Piso L3, Loja 315',
    'Sao Paulo',
    'SP',
    '01310-200',
    '(11) 3333-5555',
    '{
        "monday": {"open": "10:00", "close": "22:00", "is_closed": false},
        "tuesday": {"open": "10:00", "close": "22:00", "is_closed": false},
        "wednesday": {"open": "10:00", "close": "22:00", "is_closed": false},
        "thursday": {"open": "10:00", "close": "22:00", "is_closed": false},
        "friday": {"open": "10:00", "close": "22:00", "is_closed": false},
        "saturday": {"open": "10:00", "close": "22:00", "is_closed": false},
        "sunday": {"open": "12:00", "close": "20:00", "is_closed": false}
    }'::jsonb,
    '{
        "tables_count": 15,
        "default_prep_time_minutes": 20,
        "allow_reservations": false
    }'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    full_address = EXCLUDED.full_address,
    city = EXCLUDED.city,
    state = EXCLUDED.state,
    zip_code = EXCLUDED.zip_code,
    phone = EXCLUDED.phone,
    operating_hours = EXCLUDED.operating_hours,
    settings = EXCLUDED.settings,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Unidade do Pub Irlandes (tenant: 22222222-2222-2222-2222-222222222222)
INSERT INTO units (id, tenant_id, name, full_address, city, state, zip_code, phone, operating_hours, settings, is_active)
VALUES (
    'bbbb1111-1111-1111-1111-111111111111',
    '22222222-2222-2222-2222-222222222222',
    'Vila Madalena',
    'Rua Harmonia, 456 - Vila Madalena',
    'Sao Paulo',
    'SP',
    '05435-000',
    '(11) 4444-5555',
    '{
        "monday": {"open": "18:00", "close": "02:00", "is_closed": false},
        "tuesday": {"open": "18:00", "close": "02:00", "is_closed": false},
        "wednesday": {"open": "18:00", "close": "02:00", "is_closed": false},
        "thursday": {"open": "18:00", "close": "03:00", "is_closed": false},
        "friday": {"open": "18:00", "close": "04:00", "is_closed": false},
        "saturday": {"open": "16:00", "close": "04:00", "is_closed": false},
        "sunday": {"open": "16:00", "close": "00:00", "is_closed": false}
    }'::jsonb,
    '{
        "areas_count": 5,
        "default_prep_time_minutes": 15,
        "minimum_consumption": 50.00,
        "require_customer_photo": true
    }'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    full_address = EXCLUDED.full_address,
    city = EXCLUDED.city,
    state = EXCLUDED.state,
    zip_code = EXCLUDED.zip_code,
    phone = EXCLUDED.phone,
    operating_hours = EXCLUDED.operating_hours,
    settings = EXCLUDED.settings,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Unidade do GastroBar Central (tenant: 33333333-3333-3333-3333-333333333333)
INSERT INTO units (id, tenant_id, name, full_address, city, state, zip_code, phone, operating_hours, settings, is_active)
VALUES (
    'cccc1111-1111-1111-1111-111111111111',
    '33333333-3333-3333-3333-333333333333',
    'Jardins',
    'Rua Oscar Freire, 789 - Jardins',
    'Sao Paulo',
    'SP',
    '01426-001',
    '(11) 5555-6666',
    '{
        "monday": {"open": "12:00", "close": "00:00", "is_closed": false},
        "tuesday": {"open": "12:00", "close": "00:00", "is_closed": false},
        "wednesday": {"open": "12:00", "close": "00:00", "is_closed": false},
        "thursday": {"open": "12:00", "close": "01:00", "is_closed": false},
        "friday": {"open": "12:00", "close": "02:00", "is_closed": false},
        "saturday": {"open": "12:00", "close": "02:00", "is_closed": false},
        "sunday": {"open": "12:00", "close": "23:00", "is_closed": false}
    }'::jsonb,
    '{
        "tables_count": 25,
        "areas_count": 3,
        "default_prep_time_minutes": 20,
        "allow_reservations": true,
        "minimum_consumption": 80.00,
        "require_customer_photo": false
    }'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    full_address = EXCLUDED.full_address,
    city = EXCLUDED.city,
    state = EXCLUDED.state,
    zip_code = EXCLUDED.zip_code,
    phone = EXCLUDED.phone,
    operating_hours = EXCLUDED.operating_hours,
    settings = EXCLUDED.settings,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- UNIDADE DO TENANT SUSPENSO (para testes de bloqueio por tenant suspenso)
-- ============================================================================
INSERT INTO units (id, tenant_id, name, full_address, city, state, zip_code, phone, operating_hours, settings, is_active)
VALUES (
    'dddd9999-9999-9999-9999-999999999999',
    '99999999-9999-9999-9999-999999999999',
    'Unidade Tenant Suspenso',
    'Rua Suspensa, 999 - Centro',
    'Sao Paulo',
    'SP',
    '01310-999',
    '(11) 0000-0000',
    '{
        "monday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "tuesday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "wednesday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "thursday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "friday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "saturday": {"open": "11:00", "close": "23:00", "is_closed": false},
        "sunday": {"open": "11:00", "close": "23:00", "is_closed": false}
    }'::jsonb,
    '{
        "tables_count": 5
    }'::jsonb,
    true
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    full_address = EXCLUDED.full_address,
    city = EXCLUDED.city,
    state = EXCLUDED.state,
    zip_code = EXCLUDED.zip_code,
    phone = EXCLUDED.phone,
    operating_hours = EXCLUDED.operating_hours,
    settings = EXCLUDED.settings,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- UNIDADE INATIVA (para testes de bloqueio de operações)
-- ============================================================================
INSERT INTO units (id, tenant_id, name, full_address, city, state, zip_code, phone, operating_hours, settings, is_active)
VALUES (
    'aaaa9999-9999-9999-9999-999999999999',
    '11111111-1111-1111-1111-111111111111',
    'Unidade Fechada',
    'Rua Fechada, 999 - Centro',
    'Sao Paulo',
    'SP',
    '01310-999',
    '(11) 0000-0000',
    '{
        "monday": {"is_closed": true},
        "tuesday": {"is_closed": true},
        "wednesday": {"is_closed": true},
        "thursday": {"is_closed": true},
        "friday": {"is_closed": true},
        "saturday": {"is_closed": true},
        "sunday": {"is_closed": true}
    }'::jsonb,
    '{
        "tables_count": 0,
        "reason_inactive": "Unidade encerrada para reforma"
    }'::jsonb,
    false
)
ON CONFLICT (id) DO UPDATE SET
    name = EXCLUDED.name,
    full_address = EXCLUDED.full_address,
    city = EXCLUDED.city,
    state = EXCLUDED.state,
    zip_code = EXCLUDED.zip_code,
    phone = EXCLUDED.phone,
    operating_hours = EXCLUDED.operating_hours,
    settings = EXCLUDED.settings,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();
