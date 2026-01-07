-- Fixture: Landing Page Settings and Testimonials
-- Uso: Dados de configuração da landing page
-- Nota: Usa INSERT ... ON CONFLICT para permitir execução múltipla
--
-- UUIDs fixos para referência:
-- - LANDING_SETTINGS: 00000000-0000-0000-0000-000000000001

-- ============================================================================
-- LANDING PAGE SETTINGS
-- ============================================================================
-- Configurações globais de contato e redes sociais

INSERT INTO landing_page_settings (
    id,
    contact_email,
    contact_phone,
    whatsapp_number,
    whatsapp_message,
    social_instagram,
    social_facebook,
    social_twitter,
    social_linkedin,
    company_name,
    show_whatsapp_button,
    show_testimonials,
    show_restaurants_catalog
)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    'leonardoferreiragraciano@gmail.com',
    '(62) 99196-9319',
    '5562991969319',
    'Olá! Gostaria de saber mais sobre o Menu Digital.',
    NULL,  -- Instagram (configurar depois)
    NULL,  -- Facebook (configurar depois)
    NULL,  -- Twitter (configurar depois)
    NULL,  -- LinkedIn (configurar depois)
    'Menu Digital',
    true,  -- show_whatsapp_button
    true,  -- show_testimonials (mostrar seção mesmo sem depoimentos)
    true   -- show_restaurants_catalog
)
ON CONFLICT (id) DO UPDATE SET
    contact_email = EXCLUDED.contact_email,
    contact_phone = EXCLUDED.contact_phone,
    whatsapp_number = EXCLUDED.whatsapp_number,
    whatsapp_message = EXCLUDED.whatsapp_message,
    social_instagram = EXCLUDED.social_instagram,
    social_facebook = EXCLUDED.social_facebook,
    social_twitter = EXCLUDED.social_twitter,
    social_linkedin = EXCLUDED.social_linkedin,
    company_name = EXCLUDED.company_name,
    show_whatsapp_button = EXCLUDED.show_whatsapp_button,
    show_testimonials = EXCLUDED.show_testimonials,
    show_restaurants_catalog = EXCLUDED.show_restaurants_catalog,
    updated_at = NOW();

-- ============================================================================
-- TESTIMONIALS
-- ============================================================================
-- Depoimentos de clientes (vazio inicialmente - adicionar quando tiver clientes reais)
-- Exemplo de como adicionar depoimentos:
--
-- INSERT INTO testimonials (quote, author_name, author_role, business_name, rating, display_order, is_active)
-- VALUES (
--     'O Menu Digital revolucionou nosso atendimento. Reduzimos erros e aumentamos a satisfação dos clientes.',
--     'João Silva',
--     'Proprietário',
--     'Restaurante Sabor & Arte',
--     5,
--     1,
--     true
-- );

-- Por enquanto, não inserimos depoimentos falsos
-- A landing page vai mostrar mensagem "Em breve" quando não houver depoimentos
