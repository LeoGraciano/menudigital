-- Create tabs (comandas for bar/pub)
CREATE TABLE tabs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    tab_code VARCHAR(20) NOT NULL,
    qr_code_hash VARCHAR(64) UNIQUE NOT NULL,
    customer_name VARCHAR(255),
    customer_phone VARCHAR(20),
    customer_document VARCHAR(20),
    photo_url TEXT,
    entry_at TIMESTAMPTZ DEFAULT NOW(),
    exit_at TIMESTAMPTZ,
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'closed', 'cancelled')),
    minimum_consumption DECIMAL(10, 2) DEFAULT 0,
    credit_limit DECIMAL(10, 2),
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create unique index for tab_code per unit per day
-- Using timezone('UTC', entry_at)::DATE which is IMMUTABLE
CREATE UNIQUE INDEX idx_tabs_unit_code_date ON tabs(unit_id, tab_code, (timezone('UTC', entry_at)::DATE));

-- Create indexes
CREATE INDEX idx_tabs_tenant_id ON tabs(tenant_id);
CREATE INDEX idx_tabs_unit_id ON tabs(unit_id);
CREATE INDEX idx_tabs_status ON tabs(status);
CREATE INDEX idx_tabs_qr_code_hash ON tabs(qr_code_hash);
CREATE INDEX idx_tabs_entry_at ON tabs(entry_at);
