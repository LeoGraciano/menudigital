-- Create orders table
CREATE TABLE orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,

    -- Context (one of two)
    table_id UUID REFERENCES tables(id) ON DELETE SET NULL,
    tab_id UUID REFERENCES tabs(id) ON DELETE SET NULL,
    area_id UUID REFERENCES areas(id) ON DELETE SET NULL,

    order_number SERIAL,

    customer_name VARCHAR(255),
    customer_phone VARCHAR(20),

    status VARCHAR(30) DEFAULT 'pending' CHECK (status IN (
        'pending', 'confirmed', 'preparing', 'ready', 'delivered', 'cancelled', 'rejected'
    )),

    subtotal DECIMAL(10, 2) NOT NULL,
    discount DECIMAL(10, 2) DEFAULT 0,
    service_fee DECIMAL(10, 2) DEFAULT 0,
    total DECIMAL(10, 2) NOT NULL,

    notes TEXT,
    cancellation_reason TEXT,

    estimated_time_minutes INT,
    confirmed_at TIMESTAMPTZ,
    prep_started_at TIMESTAMPTZ,
    ready_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ,

    attendant_id UUID REFERENCES users(id) ON DELETE SET NULL,

    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),

    -- Ensure order has table OR tab (not both, not neither)
    CONSTRAINT order_context CHECK (
        (table_id IS NOT NULL AND tab_id IS NULL) OR
        (table_id IS NULL AND tab_id IS NOT NULL)
    )
);

-- Create unique index for order number per unit per day
CREATE UNIQUE INDEX idx_orders_unit_number_date ON orders(unit_id, (timezone('UTC', created_at)::DATE), order_number);

-- Create indexes
CREATE INDEX idx_orders_tenant_id ON orders(tenant_id);
CREATE INDEX idx_orders_unit_id ON orders(unit_id);
CREATE INDEX idx_orders_table_id ON orders(table_id);
CREATE INDEX idx_orders_tab_id ON orders(tab_id);
CREATE INDEX idx_orders_status ON orders(status);
CREATE INDEX idx_orders_created_at ON orders(created_at);
