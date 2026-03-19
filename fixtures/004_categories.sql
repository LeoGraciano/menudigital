-- Fixture: Categorias de cardapio
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- UUIDs fixos (somente hex: 0-9, a-f):
-- Restaurant categories: ca111111-xxxx
-- Pub categories: ca222222-xxxx

-- Categorias do Restaurante Bom Sabor
INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca111111-1111-1111-1111-000000000001', '11111111-1111-1111-1111-111111111111', NULL, 'Entradas', 'Starters', 'Pratos para comecar sua refeicao', 1, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca111111-1111-1111-1111-000000000002', '11111111-1111-1111-1111-111111111111', NULL, 'Pratos Principais', 'Main Courses', 'Nossos pratos principais', 2, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca111111-1111-1111-1111-000000000003', '11111111-1111-1111-1111-111111111111', NULL, 'Sobremesas', 'Desserts', 'Doces para finalizar', 3, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca111111-1111-1111-1111-000000000004', '11111111-1111-1111-1111-111111111111', NULL, 'Bebidas', 'Drinks', 'Bebidas diversas', 4, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca111111-1111-1111-1111-000000000005', '11111111-1111-1111-1111-111111111111', NULL, 'Bebidas Alcoolicas', 'Alcoholic Drinks', 'Cervejas, vinhos e destilados', 5, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

-- Categorias do Pub Irlandes
INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca222222-2222-2222-2222-000000000001', '22222222-2222-2222-2222-222222222222', NULL, 'Petiscos', 'Snacks', 'Porcoes e petiscos', 1, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca222222-2222-2222-2222-000000000002', '22222222-2222-2222-2222-222222222222', NULL, 'Cervejas', 'Beers', 'Cervejas artesanais e importadas', 2, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca222222-2222-2222-2222-000000000003', '22222222-2222-2222-2222-222222222222', NULL, 'Whiskeys', 'Whiskeys', 'Selecao de whiskeys irlandeses e escoceses', 3, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca222222-2222-2222-2222-000000000004', '22222222-2222-2222-2222-222222222222', NULL, 'Drinks', 'Cocktails', 'Coqueteis classicos e autorais', 4, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca222222-2222-2222-2222-000000000005', '22222222-2222-2222-2222-222222222222', NULL, 'Sem Alcool', 'Non-Alcoholic', 'Bebidas sem alcool', 5, true)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();

-- ============================================================================
-- CATEGORIA INATIVA (para testes de bloqueio de operações)
-- Items desta categoria não devem aparecer no cardápio público
-- ============================================================================
INSERT INTO categories (id, tenant_id, unit_id, name_pt, name_en, description_pt, display_order, is_active)
VALUES ('ca111111-1111-1111-1111-000000000099', '11111111-1111-1111-1111-111111111111', NULL, 'Menu Antigo', 'Old Menu', 'Categoria descontinuada - itens fora do cardapio', 99, false)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, display_order = EXCLUDED.display_order, is_active = EXCLUDED.is_active, updated_at = NOW();
