-- Remove o role super_admin do sistema
--
-- Motivação: super_admin era um bypass de todas as regras de tenant, o que é
-- anti-ético e viola o princípio de menor privilégio. Qualquer acesso a dados
-- de um tenant específico deve passar pelo tenant_admin daquela company.
--
-- Nova hierarquia:
--   Platform level: staff_admin  (gerencia tenants, sem bypass de regras)
--   Tenant level:   tenant_admin, tenant_staff, manager, employee
--
-- Usuários existentes com role super_admin são migrados para staff_admin.

-- Migrar usuários existentes
UPDATE users SET role = 'staff_admin' WHERE role = 'super_admin';

-- Atualizar constraint na tabela users
ALTER TABLE users DROP CONSTRAINT IF EXISTS users_role_check;
ALTER TABLE users ADD CONSTRAINT users_role_check
    CHECK (role IN ('staff_admin', 'tenant_admin', 'tenant_staff', 'manager', 'employee'));

-- Atualizar constraint na tabela user_invites
ALTER TABLE user_invites DROP CONSTRAINT IF EXISTS user_invites_role_check;
ALTER TABLE user_invites ADD CONSTRAINT user_invites_role_check
    CHECK (role IN ('staff_admin', 'tenant_admin', 'tenant_staff', 'manager', 'employee'));
