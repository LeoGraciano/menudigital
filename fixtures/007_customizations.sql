-- Fixture: Grupos de personalizacao e opcoes
--
-- UUIDs fixos (somente hex: 0-9, a-f):
-- Customization groups: c0111111-xxxx (restaurant)
-- Customization options: 0a111111-xxxx (restaurant)
-- Item customization groups: 1c111111-xxxx

-- Grupos de personalizacao do Restaurante
INSERT INTO customization_groups (id, tenant_id, name_pt, name_en, selection_type, min_selections, max_selections, is_required, display_order, is_active)
VALUES
    ('c0111111-1111-1111-1111-000000000001', '11111111-1111-1111-1111-111111111111', 'Ponto da Carne', 'Meat Temperature', 'single', 1, 1, true, 1, true),
    ('c0111111-1111-1111-1111-000000000002', '11111111-1111-1111-1111-111111111111', 'Acompanhamentos', 'Side Dishes', 'single', 1, 1, true, 2, true),
    ('c0111111-1111-1111-1111-000000000003', '11111111-1111-1111-1111-111111111111', 'Adicionais', 'Add-ons', 'multiple', 0, 5, false, 3, true),
    ('c0111111-1111-1111-1111-000000000004', '11111111-1111-1111-1111-111111111111', 'Sabor do Suco', 'Juice Flavor', 'single', 1, 1, true, 4, true)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    selection_type = EXCLUDED.selection_type,
    min_selections = EXCLUDED.min_selections,
    max_selections = EXCLUDED.max_selections,
    is_required = EXCLUDED.is_required,
    display_order = EXCLUDED.display_order,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

-- Opcoes: Ponto da Carne
INSERT INTO customization_options (id, group_id, name_pt, name_en, additional_price, display_order, is_available)
VALUES
    ('0a111111-1111-1111-1111-000000000001', 'c0111111-1111-1111-1111-000000000001', 'Mal Passado', 'Rare', 0, 1, true),
    ('0a111111-1111-1111-1111-000000000002', 'c0111111-1111-1111-1111-000000000001', 'Ao Ponto', 'Medium', 0, 2, true),
    ('0a111111-1111-1111-1111-000000000003', 'c0111111-1111-1111-1111-000000000001', 'Bem Passado', 'Well Done', 0, 3, true)
ON CONFLICT (id) DO UPDATE SET
    group_id = EXCLUDED.group_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    additional_price = EXCLUDED.additional_price,
    display_order = EXCLUDED.display_order,
    is_available = EXCLUDED.is_available,
    updated_at = NOW();

-- Opcoes: Acompanhamentos
INSERT INTO customization_options (id, group_id, name_pt, name_en, additional_price, display_order, is_available)
VALUES
    ('0a111111-1111-1111-1111-000000000004', 'c0111111-1111-1111-1111-000000000002', 'Arroz e Feijao', 'Rice and Beans', 0, 1, true),
    ('0a111111-1111-1111-1111-000000000005', 'c0111111-1111-1111-1111-000000000002', 'Batata Frita', 'French Fries', 0, 2, true),
    ('0a111111-1111-1111-1111-000000000006', 'c0111111-1111-1111-1111-000000000002', 'Legumes Salteados', 'Sauteed Vegetables', 0, 3, true),
    ('0a111111-1111-1111-1111-000000000007', 'c0111111-1111-1111-1111-000000000002', 'Salada', 'Salad', 0, 4, true)
ON CONFLICT (id) DO UPDATE SET
    group_id = EXCLUDED.group_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    additional_price = EXCLUDED.additional_price,
    display_order = EXCLUDED.display_order,
    is_available = EXCLUDED.is_available,
    updated_at = NOW();

-- Opcoes: Adicionais
INSERT INTO customization_options (id, group_id, name_pt, name_en, additional_price, display_order, is_available)
VALUES
    ('0a111111-1111-1111-1111-000000000008', 'c0111111-1111-1111-1111-000000000003', 'Queijo Extra', 'Extra Cheese', 5.00, 1, true),
    ('0a111111-1111-1111-1111-000000000009', 'c0111111-1111-1111-1111-000000000003', 'Bacon', 'Bacon', 8.00, 2, true),
    ('0a111111-1111-1111-1111-000000000010', 'c0111111-1111-1111-1111-000000000003', 'Ovo Frito', 'Fried Egg', 4.00, 3, true),
    ('0a111111-1111-1111-1111-000000000011', 'c0111111-1111-1111-1111-000000000003', 'Molho Extra', 'Extra Sauce', 3.00, 4, true)
ON CONFLICT (id) DO UPDATE SET
    group_id = EXCLUDED.group_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    additional_price = EXCLUDED.additional_price,
    display_order = EXCLUDED.display_order,
    is_available = EXCLUDED.is_available,
    updated_at = NOW();

-- Opcoes: Sabor do Suco
INSERT INTO customization_options (id, group_id, name_pt, name_en, additional_price, display_order, is_available)
VALUES
    ('0a111111-1111-1111-1111-000000000012', 'c0111111-1111-1111-1111-000000000004', 'Laranja', 'Orange', 0, 1, true),
    ('0a111111-1111-1111-1111-000000000013', 'c0111111-1111-1111-1111-000000000004', 'Limao', 'Lemon', 0, 2, true),
    ('0a111111-1111-1111-1111-000000000014', 'c0111111-1111-1111-1111-000000000004', 'Abacaxi', 'Pineapple', 0, 3, true),
    ('0a111111-1111-1111-1111-000000000015', 'c0111111-1111-1111-1111-000000000004', 'Maracuja', 'Passion Fruit', 0, 4, true)
ON CONFLICT (id) DO UPDATE SET
    group_id = EXCLUDED.group_id,
    name_pt = EXCLUDED.name_pt,
    name_en = EXCLUDED.name_en,
    additional_price = EXCLUDED.additional_price,
    display_order = EXCLUDED.display_order,
    is_available = EXCLUDED.is_available,
    updated_at = NOW();

-- Associar grupos aos itens
-- File Mignon (1a111111-1111-1111-1111-000000000004): Ponto da Carne + Acompanhamentos + Adicionais
INSERT INTO item_customization_groups (id, item_id, group_id, display_order)
VALUES
    ('1c111111-1111-1111-1111-000000000001', '1a111111-1111-1111-1111-000000000004', 'c0111111-1111-1111-1111-000000000001', 1),
    ('1c111111-1111-1111-1111-000000000002', '1a111111-1111-1111-1111-000000000004', 'c0111111-1111-1111-1111-000000000002', 2),
    ('1c111111-1111-1111-1111-000000000003', '1a111111-1111-1111-1111-000000000004', 'c0111111-1111-1111-1111-000000000003', 3)
ON CONFLICT (id) DO UPDATE SET
    item_id = EXCLUDED.item_id,
    group_id = EXCLUDED.group_id,
    display_order = EXCLUDED.display_order;

-- Salmao (1a111111-1111-1111-1111-000000000005): Acompanhamentos
INSERT INTO item_customization_groups (id, item_id, group_id, display_order)
VALUES
    ('1c111111-1111-1111-1111-000000000004', '1a111111-1111-1111-1111-000000000005', 'c0111111-1111-1111-1111-000000000002', 1)
ON CONFLICT (id) DO UPDATE SET
    item_id = EXCLUDED.item_id,
    group_id = EXCLUDED.group_id,
    display_order = EXCLUDED.display_order;

-- Suco Natural (1a111111-1111-1111-1111-000000000011): Sabor
INSERT INTO item_customization_groups (id, item_id, group_id, display_order)
VALUES
    ('1c111111-1111-1111-1111-000000000005', '1a111111-1111-1111-1111-000000000011', 'c0111111-1111-1111-1111-000000000004', 1)
ON CONFLICT (id) DO UPDATE SET
    item_id = EXCLUDED.item_id,
    group_id = EXCLUDED.group_id,
    display_order = EXCLUDED.display_order;
