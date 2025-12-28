-- Fixture: Tags para categorias e itens do cardapio
-- Tags sao entidades por tenant para facilitar busca e filtragem
--
-- UUIDs fixos (somente hex: 0-9, a-f):
-- Restaurant tags: fab11111-xxxx
-- Pub tags: fab22222-xxxx

-- ============================================================================
-- Tags do Restaurante Bom Sabor
-- ============================================================================

-- Tag: Vegano
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'vegano',
    'Vegano',
    'Vegan',
    '#22C55E',
    'leaf',
    true
);

-- Tag: Vegetariano
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'vegetariano',
    'Vegetariano',
    'Vegetarian',
    '#16A34A',
    'seedling',
    true
);

-- Tag: Sem Gluten
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'sem-gluten',
    'Sem Gluten',
    'Gluten Free',
    '#EAB308',
    'wheat-off',
    true
);

-- Tag: Picante
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'picante',
    'Picante',
    'Spicy',
    '#EF4444',
    'flame',
    true
);

-- Tag: Promocao
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000005',
    '11111111-1111-1111-1111-111111111111',
    'promocao',
    'Promocao',
    'On Sale',
    '#F97316',
    'tag',
    true
);

-- Tag: Novidade
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000006',
    '11111111-1111-1111-1111-111111111111',
    'novidade',
    'Novidade',
    'New',
    '#8B5CF6',
    'sparkles',
    true
);

-- Tag: Favorito (chef's choice)
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000007',
    '11111111-1111-1111-1111-111111111111',
    'favorito',
    'Favorito do Chef',
    'Chef''s Choice',
    '#EC4899',
    'heart',
    true
);

-- Tag: Inativa (para teste)
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab11111-1111-1111-1111-000000000099',
    '11111111-1111-1111-1111-111111111111',
    'tag-inativa',
    'Tag Inativa',
    'Inactive Tag',
    '#6B7280',
    NULL,
    false
);

-- ============================================================================
-- Tags do Pub Irlandes
-- ============================================================================

-- Tag: Artesanal
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab22222-2222-2222-2222-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'artesanal',
    'Artesanal',
    'Craft',
    '#D97706',
    'beer',
    true
);

-- Tag: Importado
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab22222-2222-2222-2222-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'importado',
    'Importado',
    'Imported',
    '#0EA5E9',
    'globe',
    true
);

-- Tag: Premium
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab22222-2222-2222-2222-000000000003',
    '22222222-2222-2222-2222-222222222222',
    'premium',
    'Premium',
    'Premium',
    '#F59E0B',
    'crown',
    true
);

-- Tag: Happy Hour
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab22222-2222-2222-2222-000000000004',
    '22222222-2222-2222-2222-222222222222',
    'happy-hour',
    'Happy Hour',
    'Happy Hour',
    '#10B981',
    'clock',
    true
);

-- Tag: Drink do Dia
INSERT INTO tags (id, tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
VALUES (
    'fab22222-2222-2222-2222-000000000005',
    '22222222-2222-2222-2222-222222222222',
    'drink-do-dia',
    'Drink do Dia',
    'Drink of the Day',
    '#6366F1',
    'star',
    true
);

-- ============================================================================
-- Associacoes Category <-> Tags (Restaurant)
-- ============================================================================

-- Sobremesas -> Promocao
INSERT INTO category_tags (id, category_id, tag_id)
VALUES (
    'cfab1111-1111-1111-1111-000000000001',
    'ca111111-1111-1111-1111-000000000003',
    'fab11111-1111-1111-1111-000000000005'
);

-- Entradas -> Novidade
INSERT INTO category_tags (id, category_id, tag_id)
VALUES (
    'cfab1111-1111-1111-1111-000000000002',
    'ca111111-1111-1111-1111-000000000001',
    'fab11111-1111-1111-1111-000000000006'
);

-- ============================================================================
-- Associacoes Category <-> Tags (Pub)
-- ============================================================================

-- Cervejas -> Artesanal
INSERT INTO category_tags (id, category_id, tag_id)
VALUES (
    'cfab2222-2222-2222-2222-000000000001',
    'ca222222-2222-2222-2222-000000000002',
    'fab22222-2222-2222-2222-000000000001'
);

-- Cervejas -> Importado
INSERT INTO category_tags (id, category_id, tag_id)
VALUES (
    'cfab2222-2222-2222-2222-000000000002',
    'ca222222-2222-2222-2222-000000000002',
    'fab22222-2222-2222-2222-000000000002'
);

-- Whiskeys -> Premium
INSERT INTO category_tags (id, category_id, tag_id)
VALUES (
    'cfab2222-2222-2222-2222-000000000003',
    'ca222222-2222-2222-2222-000000000003',
    'fab22222-2222-2222-2222-000000000003'
);

-- Drinks -> Happy Hour
INSERT INTO category_tags (id, category_id, tag_id)
VALUES (
    'cfab2222-2222-2222-2222-000000000004',
    'ca222222-2222-2222-2222-000000000004',
    'fab22222-2222-2222-2222-000000000004'
);
