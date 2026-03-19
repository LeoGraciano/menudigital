-- Create payments table
CREATE TABLE payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,

    order_id UUID REFERENCES orders(id) ON DELETE SET NULL,
    tab_id UUID REFERENCES tabs(id) ON DELETE SET NULL,

    amount DECIMAL(10, 2) NOT NULL,
    method VARCHAR(30) NOT NULL CHECK (method IN (
        'cash', 'pix', 'credit', 'debit', 'voucher', 'courtesy'
    )),

    status VARCHAR(20) DEFAULT 'pending' CHECK (status IN (
        'pending', 'approved', 'rejected', 'refunded'
    )),

    gateway_transaction_id VARCHAR(255),
    gateway_response JSONB,

    installments INT DEFAULT 1,
    card_brand VARCHAR(30),

    operator_id UUID REFERENCES users(id) ON DELETE SET NULL,

    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_payments_tenant_id ON payments(tenant_id);
CREATE INDEX idx_payments_unit_id ON payments(unit_id);
CREATE INDEX idx_payments_order_id ON payments(order_id);
CREATE INDEX idx_payments_tab_id ON payments(tab_id);
CREATE INDEX idx_payments_status ON payments(status);
CREATE INDEX idx_payments_method ON payments(method);
CREATE INDEX idx_payments_created_at ON payments(created_at);
