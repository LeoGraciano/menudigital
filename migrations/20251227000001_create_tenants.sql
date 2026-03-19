-- Create tenants table
CREATE TABLE tenants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug VARCHAR(100) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    business_type VARCHAR(20) NOT NULL CHECK (business_type IN ('restaurant', 'bar', 'pub', 'hybrid')),
    cnpj VARCHAR(18) UNIQUE,
    contact_email VARCHAR(255) NOT NULL,
    phone VARCHAR(20),
    logo_url TEXT,
    settings JSONB DEFAULT '{}',
    subscription_plan VARCHAR(50) DEFAULT 'trial',
    billing_type VARCHAR(20) DEFAULT 'per_unit' CHECK (billing_type IN ('per_unit', 'per_order')),
    payment_mode VARCHAR(20) DEFAULT 'manual' CHECK (payment_mode IN ('manual', 'integrated')),
    default_language VARCHAR(5) DEFAULT 'pt-BR',
    supported_languages JSONB DEFAULT '["pt-BR"]',
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'suspended', 'cancelled', 'trial')),
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create index on slug for fast lookups
CREATE INDEX idx_tenants_slug ON tenants(slug);
CREATE INDEX idx_tenants_status ON tenants(status);
