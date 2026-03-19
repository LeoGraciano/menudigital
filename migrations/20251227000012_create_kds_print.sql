-- Create kds_stations table
CREATE TABLE kds_stations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    type VARCHAR(20) NOT NULL CHECK (type IN ('kitchen', 'bar', 'expedition', 'general')),
    category_filter UUID[] DEFAULT '{}',
    warning_minutes INT DEFAULT 15,
    critical_minutes INT DEFAULT 25,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create print_jobs table
CREATE TABLE print_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    order_id UUID REFERENCES orders(id) ON DELETE SET NULL,
    tab_id UUID REFERENCES tabs(id) ON DELETE SET NULL,
    printer_name VARCHAR(100) NOT NULL,
    content TEXT NOT NULL,
    status VARCHAR(20) DEFAULT 'pending' CHECK (status IN ('pending', 'printing', 'printed', 'failed')),
    attempts INT DEFAULT 0,
    error_message TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    printed_at TIMESTAMPTZ
);

-- Create indexes
CREATE INDEX idx_kds_stations_tenant_id ON kds_stations(tenant_id);
CREATE INDEX idx_kds_stations_unit_id ON kds_stations(unit_id);
CREATE INDEX idx_kds_stations_type ON kds_stations(type);
CREATE INDEX idx_kds_stations_is_active ON kds_stations(is_active);

CREATE INDEX idx_print_jobs_tenant_id ON print_jobs(tenant_id);
CREATE INDEX idx_print_jobs_unit_id ON print_jobs(unit_id);
CREATE INDEX idx_print_jobs_order_id ON print_jobs(order_id);
CREATE INDEX idx_print_jobs_status ON print_jobs(status);
CREATE INDEX idx_print_jobs_created_at ON print_jobs(created_at);
