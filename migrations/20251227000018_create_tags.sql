-- Create tags table (entidade separada por tenant)
-- Tags podem ser vinculadas a categorias e menu_items

CREATE TABLE tags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,

    -- Nome da tag (slug-like, lowercase, sem espacos)
    name VARCHAR(50) NOT NULL,
    -- Nome de exibicao em portugues
    display_name_pt VARCHAR(100) NOT NULL,
    -- Nome de exibicao em ingles
    display_name_en VARCHAR(100),

    -- Cor para exibicao (hex)
    color VARCHAR(7) DEFAULT '#6B7280',
    -- Icone (opcional, nome do icone)
    icon VARCHAR(50),

    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),

    -- Nome unico por tenant
    UNIQUE(tenant_id, name)
);

-- Tabela de relacionamento: categorias <-> tags
CREATE TABLE category_tags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    category_id UUID NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT NOW(),

    UNIQUE(category_id, tag_id)
);

-- Tabela de relacionamento: menu_items <-> tags
CREATE TABLE menu_item_tags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    menu_item_id UUID NOT NULL REFERENCES menu_items(id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT NOW(),

    UNIQUE(menu_item_id, tag_id)
);

-- Indexes
CREATE INDEX idx_tags_tenant_id ON tags(tenant_id);
CREATE INDEX idx_tags_name ON tags(name);
CREATE INDEX idx_tags_is_active ON tags(is_active);

CREATE INDEX idx_category_tags_category_id ON category_tags(category_id);
CREATE INDEX idx_category_tags_tag_id ON category_tags(tag_id);

CREATE INDEX idx_menu_item_tags_menu_item_id ON menu_item_tags(menu_item_id);
CREATE INDEX idx_menu_item_tags_tag_id ON menu_item_tags(tag_id);

-- Comments
COMMENT ON TABLE tags IS 'Tags for categorizing and searching categories and menu items';
COMMENT ON COLUMN tags.name IS 'Slug-like name (lowercase, no spaces). Example: vegano, sem-gluten';
COMMENT ON COLUMN tags.display_name_pt IS 'Display name in Portuguese. Example: Vegano, Sem Glúten';
