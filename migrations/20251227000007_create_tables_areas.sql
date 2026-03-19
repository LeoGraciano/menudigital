-- Create tables (restaurant tables)
CREATE TABLE tables (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    number VARCHAR(20) NOT NULL,
    display_name VARCHAR(50),
    capacity INT,
    qr_code_hash VARCHAR(64) UNIQUE NOT NULL,
    qr_code_url TEXT,
    location VARCHAR(100),
    status VARCHAR(20) DEFAULT 'available' CHECK (status IN ('available', 'occupied', 'reserved', 'inactive')),
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(unit_id, number)
);

-- Create areas (bar/pub areas)
CREATE TABLE areas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    name_pt VARCHAR(100) NOT NULL,
    name_en VARCHAR(100),
    description_pt TEXT,
    description_en TEXT,
    max_capacity INT,
    image_url TEXT,
    display_order INT DEFAULT 0,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(unit_id, name_pt)
);

-- Create indexes
CREATE INDEX idx_tables_tenant_id ON tables(tenant_id);
CREATE INDEX idx_tables_unit_id ON tables(unit_id);
CREATE INDEX idx_tables_status ON tables(status);
CREATE INDEX idx_tables_qr_code_hash ON tables(qr_code_hash);

CREATE INDEX idx_areas_tenant_id ON areas(tenant_id);
CREATE INDEX idx_areas_unit_id ON areas(unit_id);
CREATE INDEX idx_areas_is_active ON areas(is_active);
