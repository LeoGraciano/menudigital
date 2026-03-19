-- Migration: Create landing page settings and testimonials tables
-- Purpose: Store configurable content for the landing page
-- Date: 2026-01-06

-- ============================================================================
-- LANDING PAGE SETTINGS
-- ============================================================================
-- Configurações globais da landing page (contato, redes sociais, etc.)
-- Esta é uma tabela singleton - apenas um registro global

CREATE TABLE IF NOT EXISTS landing_page_settings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    -- Contact Information
    contact_email VARCHAR(255),
    contact_phone VARCHAR(20),
    whatsapp_number VARCHAR(20),
    whatsapp_message TEXT DEFAULT 'Olá! Gostaria de saber mais sobre o Menu Digital.',

    -- Social Media Links
    social_instagram VARCHAR(255),
    social_facebook VARCHAR(255),
    social_twitter VARCHAR(255),
    social_linkedin VARCHAR(255),

    -- Company Info
    company_name VARCHAR(100) DEFAULT 'Menu Digital',
    company_cnpj VARCHAR(20),
    company_address TEXT,

    -- Legal
    terms_url VARCHAR(255),
    privacy_policy_url VARCHAR(255),

    -- Feature Flags
    show_whatsapp_button BOOLEAN DEFAULT false,
    show_testimonials BOOLEAN DEFAULT true,
    show_restaurants_catalog BOOLEAN DEFAULT true,

    -- Metadata
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Trigger para atualizar updated_at
CREATE TRIGGER update_landing_page_settings_updated_at
    BEFORE UPDATE ON landing_page_settings
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- ============================================================================
-- TESTIMONIALS
-- ============================================================================
-- Depoimentos de clientes para exibir na landing page

CREATE TABLE IF NOT EXISTS testimonials (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    -- Content
    quote TEXT NOT NULL,
    author_name VARCHAR(100) NOT NULL,
    author_role VARCHAR(100),
    business_name VARCHAR(100),

    -- Optional avatar
    avatar_url VARCHAR(255),

    -- Rating (1-5 stars)
    rating SMALLINT DEFAULT 5 CHECK (rating >= 1 AND rating <= 5),

    -- Ordering and visibility
    display_order INTEGER DEFAULT 0,
    is_active BOOLEAN DEFAULT true,

    -- Metadata
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index for active testimonials ordered by display_order
CREATE INDEX idx_testimonials_active_order ON testimonials(is_active, display_order) WHERE is_active = true;

-- Trigger para atualizar updated_at
CREATE TRIGGER update_testimonials_updated_at
    BEFORE UPDATE ON testimonials
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- ============================================================================
-- INITIAL DATA
-- ============================================================================
-- Insert default empty settings (will be populated via fixtures)

INSERT INTO landing_page_settings (id)
VALUES ('00000000-0000-0000-0000-000000000001')
ON CONFLICT (id) DO NOTHING;
