-- Adicionar role tenant_staff
--
-- Hierarquia de roles:
-- Platform level: super_admin (console only), staff_admin
-- Tenant level: tenant_admin, tenant_staff, manager, employee
--
-- tenant_staff: Pode auxiliar tenant_admin em algumas funcoes administrativas
-- mas nao tem acesso a funcoes de alto impacto (ex: deletar tenant, mudar billing)

-- Atualizar constraint na tabela users
ALTER TABLE users DROP CONSTRAINT IF EXISTS users_role_check;
ALTER TABLE users ADD CONSTRAINT users_role_check
    CHECK (role IN ('super_admin', 'staff_admin', 'tenant_admin', 'tenant_staff', 'manager', 'employee'));

-- Atualizar constraint na tabela user_invites
ALTER TABLE user_invites DROP CONSTRAINT IF EXISTS user_invites_role_check;
ALTER TABLE user_invites ADD CONSTRAINT user_invites_role_check
    CHECK (role IN ('staff_admin', 'tenant_admin', 'tenant_staff', 'manager', 'employee'));
