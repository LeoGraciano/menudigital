-- Fixture: Tenants de teste
-- Uso: Dados base para desenvolvimento e testes
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- UUIDs fixos para referência nos testes:
-- - TENANT_RESTAURANT: 11111111-1111-1111-1111-111111111111
-- - TENANT_PUB: 22222222-2222-2222-2222-222222222222
-- - TENANT_HYBRID: 33333333-3333-3333-3333-333333333333

-- Tenant 1: Restaurante (modelo com mesas fixas)
INSERT INTO tenants (
    id, slug, name, business_type, cnpj, contact_email, phone,
    subscription_plan, billing_type, payment_mode, default_language, status, settings
)
VALUES (
    '11111111-1111-1111-1111-111111111111',
    'restaurante-bom-sabor',
    'Restaurante Bom Sabor',
    'restaurant',
    '12.345.678/0001-90',
    'contato@bomsabor.com',
    '(11) 99999-8888',
    'professional',
    'per_unit',
    'manual',
    'pt-BR',
    'active',
    '{
        "roles": [
            {"system_role": "tenant_admin", "display_name_pt": "Administrador", "display_name_en": "Administrator", "is_enabled": true},
            {"system_role": "manager", "display_name_pt": "Gerente", "display_name_en": "Manager", "is_enabled": true},
            {"system_role": "waiter", "display_name_pt": "Garçom", "display_name_en": "Waiter", "is_enabled": true},
            {"system_role": "kitchen", "display_name_pt": "Cozinha", "display_name_en": "Kitchen", "is_enabled": true},
            {"system_role": "cashier", "display_name_pt": "Caixa", "display_name_en": "Cashier", "is_enabled": true}
        ],
        "theme": {"primary_color": "#2E7D32", "secondary_color": "#FFA000"},
        "service_fee_enabled": true,
        "service_fee_percentage": 10.0
    }'::jsonb
)
ON CONFLICT (id) DO UPDATE SET
    slug = EXCLUDED.slug,
    name = EXCLUDED.name,
    business_type = EXCLUDED.business_type,
    cnpj = EXCLUDED.cnpj,
    contact_email = EXCLUDED.contact_email,
    phone = EXCLUDED.phone,
    subscription_plan = EXCLUDED.subscription_plan,
    billing_type = EXCLUDED.billing_type,
    payment_mode = EXCLUDED.payment_mode,
    default_language = EXCLUDED.default_language,
    status = EXCLUDED.status,
    settings = EXCLUDED.settings,
    updated_at = NOW();

-- ============================================================================
-- TENANT SUSPENSO (para testes de bloqueio - todas URLs retornam 404)
-- IMPORTANTE: Quando tenant está suspenso/cancelado, NUNCA revelar motivo
-- ao cliente. Retornar sempre 404 genérico para proteger informações.
-- ============================================================================
INSERT INTO tenants (
    id, slug, name, business_type, cnpj, contact_email, phone,
    subscription_plan, billing_type, payment_mode, default_language, status, settings
)
VALUES (
    '99999999-9999-9999-9999-999999999999',
    'estabelecimento-suspenso',
    'Estabelecimento Suspenso',
    'restaurant',
    '99.999.999/0001-99',
    'suspenso@example.com',
    '(11) 90000-0000',
    'basic',
    'per_unit',
    'manual',
    'pt-BR',
    'suspended',
    '{}'::jsonb
)
ON CONFLICT (id) DO UPDATE SET
    slug = EXCLUDED.slug,
    name = EXCLUDED.name,
    business_type = EXCLUDED.business_type,
    cnpj = EXCLUDED.cnpj,
    contact_email = EXCLUDED.contact_email,
    phone = EXCLUDED.phone,
    subscription_plan = EXCLUDED.subscription_plan,
    billing_type = EXCLUDED.billing_type,
    payment_mode = EXCLUDED.payment_mode,
    default_language = EXCLUDED.default_language,
    status = EXCLUDED.status,
    settings = EXCLUDED.settings,
    updated_at = NOW();

-- Tenant 2: Pub (modelo com comandas/tabs e áreas)
INSERT INTO tenants (
    id, slug, name, business_type, cnpj, contact_email, phone,
    subscription_plan, billing_type, payment_mode, default_language, status, settings
)
VALUES (
    '22222222-2222-2222-2222-222222222222',
    'pub-irlandes',
    'The Irish Pub',
    'pub',
    '98.765.432/0001-10',
    'contato@pubirlandes.com',
    '(11) 98888-7777',
    'professional',
    'per_order',
    'integrated',
    'pt-BR',
    'active',
    '{
        "roles": [
            {"system_role": "tenant_admin", "display_name_pt": "Dono", "display_name_en": "Owner", "is_enabled": true},
            {"system_role": "manager", "display_name_pt": "Gerente", "display_name_en": "Manager", "is_enabled": true},
            {"system_role": "waiter", "display_name_pt": "Atendente", "display_name_en": "Attendant", "is_enabled": true},
            {"system_role": "kitchen", "display_name_pt": "Cozinha", "display_name_en": "Kitchen", "is_enabled": true},
            {"system_role": "cashier", "display_name_pt": "Caixa", "display_name_en": "Cashier", "is_enabled": true},
            {"system_role": "reception", "display_name_pt": "Recepção", "display_name_en": "Reception", "is_enabled": true}
        ],
        "theme": {"primary_color": "#1B5E20", "secondary_color": "#FF8F00"},
        "service_fee_enabled": false,
        "minimum_consumption_enabled": true,
        "minimum_consumption_value": 50.0,
        "require_customer_photo": true
    }'::jsonb
)
ON CONFLICT (id) DO UPDATE SET
    slug = EXCLUDED.slug,
    name = EXCLUDED.name,
    business_type = EXCLUDED.business_type,
    cnpj = EXCLUDED.cnpj,
    contact_email = EXCLUDED.contact_email,
    phone = EXCLUDED.phone,
    subscription_plan = EXCLUDED.subscription_plan,
    billing_type = EXCLUDED.billing_type,
    payment_mode = EXCLUDED.payment_mode,
    default_language = EXCLUDED.default_language,
    status = EXCLUDED.status,
    settings = EXCLUDED.settings,
    updated_at = NOW();

-- Tenant 3: Híbrido (Restaurante + Bar - opera nos dois modelos)
INSERT INTO tenants (
    id, slug, name, business_type, cnpj, contact_email, phone,
    subscription_plan, billing_type, payment_mode, default_language, status, settings
)
VALUES (
    '33333333-3333-3333-3333-333333333333',
    'gastrobar-central',
    'GastroBar Central',
    'hybrid',
    '11.222.333/0001-44',
    'contato@gastrobar.com',
    '(11) 97777-6666',
    'enterprise',
    'per_unit',
    'integrated',
    'pt-BR',
    'active',
    '{
        "roles": [
            {"system_role": "tenant_admin", "display_name_pt": "Proprietário", "display_name_en": "Owner", "is_enabled": true},
            {"system_role": "manager", "display_name_pt": "Gerente Geral", "display_name_en": "General Manager", "is_enabled": true},
            {"system_role": "waiter", "display_name_pt": "Atendente", "display_name_en": "Server", "is_enabled": true},
            {"system_role": "kitchen", "display_name_pt": "Chef", "display_name_en": "Chef", "is_enabled": true},
            {"system_role": "cashier", "display_name_pt": "Financeiro", "display_name_en": "Finance", "is_enabled": true},
            {"system_role": "reception", "display_name_pt": "Hostess", "display_name_en": "Hostess", "is_enabled": true}
        ],
        "theme": {"primary_color": "#4A148C", "secondary_color": "#FFD600"},
        "service_fee_enabled": true,
        "service_fee_percentage": 12.0,
        "minimum_consumption_enabled": true,
        "minimum_consumption_value": 80.0,
        "require_customer_photo": false
    }'::jsonb
)
ON CONFLICT (id) DO UPDATE SET
    slug = EXCLUDED.slug,
    name = EXCLUDED.name,
    business_type = EXCLUDED.business_type,
    cnpj = EXCLUDED.cnpj,
    contact_email = EXCLUDED.contact_email,
    phone = EXCLUDED.phone,
    subscription_plan = EXCLUDED.subscription_plan,
    billing_type = EXCLUDED.billing_type,
    payment_mode = EXCLUDED.payment_mode,
    default_language = EXCLUDED.default_language,
    status = EXCLUDED.status,
    settings = EXCLUDED.settings,
    updated_at = NOW();
