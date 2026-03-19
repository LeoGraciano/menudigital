-- Fixture: Itens do cardapio
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- UUIDs fixos (somente hex: 0-9, a-f):
-- Restaurant items: 1a111111-xxxx
-- Pub items: 1a222222-xxxx
--
-- Imagens: URLs do Unsplash (gratuitas, alta qualidade)

-- Itens do Restaurante Bom Sabor
-- Entradas (category ca111111-1111-1111-1111-000000000001)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000001', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000001', 'ENT001', 'Bolinho de Bacalhau', 'Codfish Croquettes', '6 unidades de bolinho artesanal', 32.90, 15, true, 1, 'kitchen', 'https://images.unsplash.com/photo-1626082927389-6cd097cdc6ec?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000002', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000001', 'ENT002', 'Carpaccio', 'Beef Carpaccio', 'Carpaccio de file mignon com rucula e parmesao', 45.90, 10, true, 2, 'kitchen', 'https://images.unsplash.com/photo-1588168333986-5078d3ae3976?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000003', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000001', 'ENT003', 'Bruschetta', 'Bruschetta', 'Pao italiano com tomate, manjericao e azeite', 28.90, 10, true, 3, 'kitchen', 'https://images.unsplash.com/photo-1572695157366-5e585ab2b69f?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Pratos Principais (category ca111111-1111-1111-1111-000000000002)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000004', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000002', 'PRI001', 'File Mignon', 'Filet Mignon', 'File mignon grelhado com molho madeira', 89.90, 25, true, 1, 'kitchen', 'https://images.unsplash.com/photo-1558030006-450675393462?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000005', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000002', 'PRI002', 'Salmao Grelhado', 'Grilled Salmon', 'Salmao grelhado com legumes salteados', 79.90, 20, true, 2, 'kitchen', 'https://images.unsplash.com/photo-1467003909585-2f8a72700288?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000006', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000002', 'PRI003', 'Risoto de Camarao', 'Shrimp Risotto', 'Risoto cremoso com camaroes', 72.90, 30, true, 3, 'kitchen', 'https://images.unsplash.com/photo-1633964913295-ceb43826e7c9?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Sobremesas (category ca111111-1111-1111-1111-000000000003)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000007', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000003', 'SOB001', 'Petit Gateau', 'Chocolate Lava Cake', 'Bolo de chocolate com sorvete', 32.90, 15, true, 1, 'kitchen', 'https://images.unsplash.com/photo-1624353365286-3f8d62daad51?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000008', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000003', 'SOB002', 'Cheesecake', 'Cheesecake', 'Cheesecake de frutas vermelhas', 28.90, 5, true, 2, 'kitchen', 'https://images.unsplash.com/photo-1533134242443-d4fd215305ad?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Bebidas (category ca111111-1111-1111-1111-000000000004)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000009', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000004', 'BEB001', 'Agua Mineral', 'Mineral Water', 'Agua mineral 500ml', 6.90, 1, true, 1, 'bar', 'https://images.unsplash.com/photo-1548839140-29a749e1cf4d?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000010', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000004', 'BEB002', 'Refrigerante', 'Soda', 'Lata 350ml', 8.90, 1, true, 2, 'bar', 'https://images.unsplash.com/photo-1622483767028-3f66f32aef97?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000011', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000004', 'BEB003', 'Suco Natural', 'Fresh Juice', 'Suco natural 300ml', 12.90, 5, true, 3, 'bar', 'https://images.unsplash.com/photo-1600271886742-f049cd451bba?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Bebidas Alcoolicas (category ca111111-1111-1111-1111-000000000005)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000012', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000005', 'ALC001', 'Cerveja Artesanal', 'Craft Beer', 'Long neck 355ml', 18.90, 1, true, 1, 'bar', 'https://images.unsplash.com/photo-1535958636474-b021ee887b13?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000013', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000005', 'ALC002', 'Taca de Vinho', 'Wine Glass', 'Taca de vinho tinto ou branco', 25.90, 1, true, 2, 'bar', 'https://images.unsplash.com/photo-1510812431401-41d2bd2722f3?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Itens do Pub Irlandes
-- Petiscos (category ca222222-2222-2222-2222-000000000001)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000001', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000001', 'PET001', 'Fish and Chips', 'Fish and Chips', 'Peixe empanado com batatas fritas', 52.90, 20, true, 1, 'kitchen', 'https://images.unsplash.com/photo-1579208030886-b1a5ed34bcac?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000002', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000001', 'PET002', 'Onion Rings', 'Onion Rings', 'Aneis de cebola empanados', 32.90, 15, true, 2, 'kitchen', 'https://images.unsplash.com/photo-1639024471283-03518883512d?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000003', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000001', 'PET003', 'Chicken Wings', 'Chicken Wings', 'Asinhas de frango com molho buffalo', 45.90, 20, true, 3, 'kitchen', 'https://images.unsplash.com/photo-1608039829572-25e8182a7e48?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Cervejas (category ca222222-2222-2222-2222-000000000002)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000004', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000002', 'CER001', 'Guinness', 'Guinness', 'Pint 568ml', 32.90, 2, true, 1, 'bar', 'https://images.unsplash.com/photo-1608270586620-248524c67de9?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000005', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000002', 'CER002', 'Kilkenny', 'Kilkenny', 'Pint 568ml', 29.90, 2, true, 2, 'bar', 'https://images.unsplash.com/photo-1566633806327-68e152aaf26d?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000006', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000002', 'CER003', 'IPA Artesanal', 'Craft IPA', 'Copo 400ml', 24.90, 2, true, 3, 'bar', 'https://images.unsplash.com/photo-1571613316887-6f8d5cbf7ef7?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Whiskeys (category ca222222-2222-2222-2222-000000000003)
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000007', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000003', 'WHI001', 'Jameson', 'Jameson', 'Dose 50ml', 28.90, 1, true, 1, 'bar', 'https://images.unsplash.com/photo-1527281400683-1aae777175f8?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000008', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000003', 'WHI002', 'Bushmills', 'Bushmills', 'Dose 50ml', 32.90, 1, true, 2, 'bar', 'https://images.unsplash.com/photo-1569529465841-dfecdab7503b?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a222222-2222-2222-2222-000000000009', '22222222-2222-2222-2222-222222222222', 'ca222222-2222-2222-2222-000000000003', 'WHI003', 'Redbreast 12', 'Redbreast 12', 'Dose 50ml', 48.90, 1, true, 3, 'bar', 'https://images.unsplash.com/photo-1602081115068-abc3626bf212?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- ============================================================================
-- ITENS INATIVOS E INDISPONÍVEIS (para testes de bloqueio de operações)
-- ============================================================================

-- Item INDISPONÍVEL (is_available = false) - existe mas temporariamente sem estoque
-- Pode ser reativado a qualquer momento
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000098', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000002', 'PRI098', 'Lagosta Thermidor', 'Lobster Thermidor', 'Lagosta gratinada - ESGOTADO', 189.90, 35, false, 98, 'kitchen', 'https://images.unsplash.com/photo-1559737558-2f5a35f4523b?w=400&h=300&fit=crop')
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();

-- Item em CATEGORIA INATIVA - item ativo mas categoria está desativada
-- Não deve aparecer no cardápio porque a categoria está inativa
INSERT INTO menu_items (id, tenant_id, category_id, internal_code, name_pt, name_en, description_pt, price, prep_time_minutes, is_available, display_order, destination, image_url)
VALUES ('1a111111-1111-1111-1111-000000000099', '11111111-1111-1111-1111-111111111111', 'ca111111-1111-1111-1111-000000000099', 'OLD001', 'Prato Descontinuado', 'Discontinued Dish', 'Item do menu antigo - nao disponivel', 99.90, 30, true, 1, 'kitchen', NULL)
ON CONFLICT (id) DO UPDATE SET name_pt = EXCLUDED.name_pt, name_en = EXCLUDED.name_en, description_pt = EXCLUDED.description_pt, price = EXCLUDED.price, prep_time_minutes = EXCLUDED.prep_time_minutes, is_available = EXCLUDED.is_available, display_order = EXCLUDED.display_order, destination = EXCLUDED.destination, image_url = EXCLUDED.image_url, updated_at = NOW();
