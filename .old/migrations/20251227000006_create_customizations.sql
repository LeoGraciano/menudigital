-- Create customization_groups table
CREATE TABLE customization_groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name_pt VARCHAR(100) NOT NULL,
    name_en VARCHAR(100),
    description_pt TEXT,
    description_en TEXT,
    selection_type VARCHAR(20) NOT NULL CHECK (selection_type IN ('single', 'multiple')),
    min_selections INT DEFAULT 0,
    max_selections INT DEFAULT 1,
    is_required BOOLEAN DEFAULT false,
    display_order INT DEFAULT 0,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create customization_options table
CREATE TABLE customization_options (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    group_id UUID NOT NULL REFERENCES customization_groups(id) ON DELETE CASCADE,
    name_pt VARCHAR(100) NOT NULL,
    name_en VARCHAR(100),
    description_pt TEXT,
    description_en TEXT,
    additional_price DECIMAL(10, 2) DEFAULT 0,
    is_available BOOLEAN DEFAULT true,
    display_order INT DEFAULT 0,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create item_customization_groups junction table
CREATE TABLE item_customization_groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id UUID NOT NULL REFERENCES menu_items(id) ON DELETE CASCADE,
    group_id UUID NOT NULL REFERENCES customization_groups(id) ON DELETE CASCADE,
    display_order INT DEFAULT 0,
    UNIQUE(item_id, group_id)
);

-- Create indexes
CREATE INDEX idx_customization_groups_tenant_id ON customization_groups(tenant_id);
CREATE INDEX idx_customization_groups_is_active ON customization_groups(is_active);
CREATE INDEX idx_customization_options_group_id ON customization_options(group_id);
CREATE INDEX idx_customization_options_is_available ON customization_options(is_available);
CREATE INDEX idx_item_customization_groups_item_id ON item_customization_groups(item_id);
CREATE INDEX idx_item_customization_groups_group_id ON item_customization_groups(group_id);
