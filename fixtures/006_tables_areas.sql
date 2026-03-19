-- Fixture: Mesas e Áreas
-- UUIDs usam apenas caracteres hexadecimais (0-9, a-f)
--
-- Campos de identificação:
-- - number: Código interno único por unit (ex: "01", "02", "V1")
-- - display_name: Nome personalizado pelo tenant para fácil identificação
--   Exemplos: "Mesa 1 Bar Molhado", "Mesa no Mangalo", "Varanda 02"
-- - location: Área/setor onde a mesa está

-- Mesas do Restaurante Bom Sabor - Centro
INSERT INTO tables (id, tenant_id, unit_id, number, display_name, capacity, location, qr_code_hash, status, is_active)
VALUES
    -- Mesas internas do salão principal
    ('aabb1111-1111-1111-1111-000000000001', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', '01', 'Mesa 01 - Entrada', 4, 'Salão Principal', 'qr_table_01_abc123', 'available', true),
    ('aabb1111-1111-1111-1111-000000000002', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', '02', 'Mesa 02 - Janela', 4, 'Salão Principal', 'qr_table_02_def456', 'available', true),
    ('aabb1111-1111-1111-1111-000000000003', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', '03', 'Mesa 03 - Casal', 2, 'Salão Principal', 'qr_table_03_ghi789', 'available', true),
    ('aabb1111-1111-1111-1111-000000000004', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', '04', 'Mesa 04 - Família', 6, 'Salão Principal', 'qr_table_04_jkl012', 'available', true),
    ('aabb1111-1111-1111-1111-000000000005', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', '05', 'Mesa Grande - Grupo', 8, 'Salão Principal', 'qr_table_05_mno345', 'available', true),
    -- Mesas na varanda/área externa
    ('aabb1111-1111-1111-1111-000000000006', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'V1', 'Varanda 01 - Vista Jardim', 4, 'Varanda', 'qr_table_v1_pqr678', 'available', true),
    ('aabb1111-1111-1111-1111-000000000007', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'V2', 'Varanda 02 - Canto', 4, 'Varanda', 'qr_table_v2_stu901', 'available', true),
    -- Mesas especiais
    ('aabb1111-1111-1111-1111-000000000008', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'VIP1', 'Reservado VIP', 10, 'Área VIP', 'qr_table_vip1_xyz123', 'available', true),
    ('aabb1111-1111-1111-1111-000000000009', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'BAR1', 'Balcão Bar - Assento 1', 1, 'Balcão do Bar', 'qr_table_bar1_abc456', 'available', true),
    ('aabb1111-1111-1111-1111-000000000010', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'BAR2', 'Balcão Bar - Assento 2', 1, 'Balcão do Bar', 'qr_table_bar2_def789', 'available', true),
    -- Mesa dedicada para testes de ativação/desativação (sem sessão)
    ('aabb1111-1111-1111-1111-000000000011', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'TEST1', 'Mesa Teste Ativação', 2, 'Testes', 'qr_table_test1_abc789', 'available', true),
    -- Mesa dedicada para testes de unidade de sessão (sem sessão)
    ('aabb1111-1111-1111-1111-000000000012', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'UNIT1', 'Mesa Unit Test Session', 2, 'Testes', 'qr_table_unit1_def456', 'available', true),
    -- Mesa dedicada para testes de lifecycle de sessão
    ('aabb1111-1111-1111-1111-000000000013', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'UNIT2', 'Mesa Unit Test Lifecycle', 2, 'Testes', 'qr_table_unit2_ghi789', 'available', true),
    -- Mesa dedicada para teste de acesso a sessão ativa existente (NÃO MODIFICAR)
    ('aabb1111-1111-1111-1111-000000000014', '11111111-1111-1111-1111-111111111111', 'aaaa1111-1111-1111-1111-111111111111', 'UNIT3', 'Mesa Unit Test Active Session', 2, 'Testes', 'qr_table_unit3_jkl012', 'available', true),
    -- Mesas do Pub Irlandês (tenant 22222...)
    ('aabb2222-2222-2222-2222-000000000001', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'P01', 'Mesa Pub 01', 4, 'Salão', 'qr_pub_table_01_abc123', 'available', true),
    ('aabb2222-2222-2222-2222-000000000002', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'P02', 'Mesa Pub 02', 4, 'Salão', 'qr_pub_table_02_def456', 'available', true),
    ('aabb2222-2222-2222-2222-000000000003', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'P03', 'Mesa Pub 03', 6, 'Terraço', 'qr_pub_table_03_ghi789', 'available', true)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    number = EXCLUDED.number,
    display_name = EXCLUDED.display_name,
    capacity = EXCLUDED.capacity,
    location = EXCLUDED.location,
    qr_code_hash = EXCLUDED.qr_code_hash,
    status = EXCLUDED.status,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Áreas do Pub Irlandês
INSERT INTO areas (id, tenant_id, unit_id, name_pt, name_en, description_pt, max_capacity, display_order, is_active)
VALUES
    ('ccdd2222-2222-2222-2222-000000000001', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'Bar', 'Bar', 'Área do balcão do bar', 20, 1, true),
    ('ccdd2222-2222-2222-2222-000000000002', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'Salão Principal', 'Main Hall', 'Salão principal com mesas', 50, 2, true),
    ('ccdd2222-2222-2222-2222-000000000003', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'Pista de Dança', 'Dance Floor', 'Área de dança', 80, 3, true),
    ('ccdd2222-2222-2222-2222-000000000004', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'Área VIP', 'VIP Area', 'Área reservada VIP', 30, 4, true),
    ('ccdd2222-2222-2222-2222-000000000005', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'Terraço', 'Terrace', 'Área externa com vista', 40, 5, true),
    ('ccdd2222-2222-2222-2222-000000000006', '22222222-2222-2222-2222-222222222222', 'bbbb1111-1111-1111-1111-111111111111', 'Sinuca', 'Pool Room', 'Sala de sinuca', 15, 6, true)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    description_pt = EXCLUDED.description_pt,
    max_capacity = EXCLUDED.max_capacity,
    display_order = EXCLUDED.display_order,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- GASTROBAR CENTRAL (Híbrido - tenant 33333...)
-- Modelo: Restaurante durante o dia, Bar à noite
-- Suporta AMBOS: session tabs (mesas) E standalone tabs (comandas CPF)
-- ============================================================================

-- Mesas do GastroBar (área restaurante)
INSERT INTO tables (id, tenant_id, unit_id, number, display_name, capacity, location, qr_code_hash, status, is_active)
VALUES
    -- Mesas do restaurante (almoço/jantar)
    ('aabb3333-3333-3333-3333-000000000001', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'G01', 'Mesa 01 - Entrada', 4, 'Restaurante', 'qr_gastro_01_abc123', 'available', true),
    ('aabb3333-3333-3333-3333-000000000002', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'G02', 'Mesa 02 - Janela', 4, 'Restaurante', 'qr_gastro_02_def456', 'available', true),
    ('aabb3333-3333-3333-3333-000000000003', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'G03', 'Mesa 03 - Casal', 2, 'Restaurante', 'qr_gastro_03_ghi789', 'available', true),
    ('aabb3333-3333-3333-3333-000000000004', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'G04', 'Mesa 04 - Grupo', 6, 'Restaurante', 'qr_gastro_04_jkl012', 'available', true),
    -- Mesas do bar (noite)
    ('aabb3333-3333-3333-3333-000000000005', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'B01', 'Bar 01 - Alta', 4, 'Bar', 'qr_gastro_b01_mno345', 'available', true),
    ('aabb3333-3333-3333-3333-000000000006', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'B02', 'Bar 02 - Alta', 4, 'Bar', 'qr_gastro_b02_pqr678', 'available', true),
    -- Lounge VIP
    ('aabb3333-3333-3333-3333-000000000007', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'VIP', 'Lounge VIP', 8, 'VIP', 'qr_gastro_vip_stu901', 'available', true)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    number = EXCLUDED.number,
    display_name = EXCLUDED.display_name,
    capacity = EXCLUDED.capacity,
    location = EXCLUDED.location,
    qr_code_hash = EXCLUDED.qr_code_hash,
    status = EXCLUDED.status,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Áreas do GastroBar (para comandas standalone à noite)
INSERT INTO areas (id, tenant_id, unit_id, name_pt, name_en, description_pt, max_capacity, display_order, is_active)
VALUES
    ('ccdd3333-3333-3333-3333-000000000001', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'Bar', 'Bar', 'Área do bar com drinks', 30, 1, true),
    ('ccdd3333-3333-3333-3333-000000000002', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'Lounge', 'Lounge', 'Área lounge com sofás', 40, 2, true),
    ('ccdd3333-3333-3333-3333-000000000003', '33333333-3333-3333-3333-333333333333', 'cccc1111-1111-1111-1111-111111111111', 'Terraço', 'Terrace', 'Terraço ao ar livre', 25, 3, true)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    description_pt = EXCLUDED.description_pt,
    max_capacity = EXCLUDED.max_capacity,
    display_order = EXCLUDED.display_order,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- ============================================================================
-- ENTIDADES INATIVAS (para testes de bloqueio de operações)
-- ============================================================================

-- Mesa inativa (não pode criar sessões, não aparece em listagem padrão)
INSERT INTO tables (id, tenant_id, unit_id, number, display_name, capacity, location, qr_code_hash, status, is_active)
VALUES (
    'aabb1111-1111-1111-1111-000000000099',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'X99',
    'Mesa Inativa - Em Manutenção',
    4,
    'Depósito',
    'qr_table_inactive_xyz999',
    'inactive',
    false
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    number = EXCLUDED.number,
    display_name = EXCLUDED.display_name,
    capacity = EXCLUDED.capacity,
    location = EXCLUDED.location,
    qr_code_hash = EXCLUDED.qr_code_hash,
    status = EXCLUDED.status,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Área inativa (não pode criar tabs standalone, não aparece em listagem padrão)
INSERT INTO areas (id, tenant_id, unit_id, name_pt, name_en, description_pt, max_capacity, display_order, is_active)
VALUES (
    'ccdd2222-2222-2222-2222-000000000099',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'Área Fechada',
    'Closed Area',
    'Área temporariamente fechada para reforma',
    0,
    99,
    false
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    description_pt = EXCLUDED.description_pt,
    max_capacity = EXCLUDED.max_capacity,
    display_order = EXCLUDED.display_order,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();
