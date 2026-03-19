-- Create menu_items table
CREATE TABLE menu_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    category_id UUID NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    internal_code VARCHAR(50),
    name_pt VARCHAR(255) NOT NULL,
    name_en VARCHAR(255),
    description_pt TEXT,
    description_en TEXT,
    short_description_pt VARCHAR(150),
    short_description_en VARCHAR(150),
    price DECIMAL(10, 2) NOT NULL,
    promotional_price DECIMAL(10, 2),
    image_url TEXT,
    additional_images JSONB DEFAULT '[]',
    prep_time_minutes INT,
    calories INT,
    nutritional_info JSONB,
    allergens JSONB DEFAULT '[]',
    tags JSONB DEFAULT '[]',
    is_featured BOOLEAN DEFAULT false,
    is_available BOOLEAN DEFAULT true,
    display_order INT DEFAULT 0,
    destination VARCHAR(20) DEFAULT 'kitchen' CHECK (destination IN ('kitchen', 'bar', 'both')),
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_menu_items_tenant_id ON menu_items(tenant_id);
CREATE INDEX idx_menu_items_category_id ON menu_items(category_id);
CREATE INDEX idx_menu_items_is_available ON menu_items(is_available);
CREATE INDEX idx_menu_items_is_featured ON menu_items(is_featured);
CREATE INDEX idx_menu_items_display_order ON menu_items(display_order);
