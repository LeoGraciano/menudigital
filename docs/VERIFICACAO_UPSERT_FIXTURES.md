# Verificação de UPSERT nos Fixtures

**Data:** 14/01/2026  
**Status:** ✅ Verificado

---

## 📋 Resumo

Todos os fixtures **já estão usando UPSERT** (`INSERT ... ON CONFLICT`) para garantir que múltiplos reloads não criem instâncias duplicadas.

---

## ✅ Fixtures Verificados

| Arquivo | Status | Observações |
|---------|--------|-------------|
| `001_tenants.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `002_units.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `003a_users.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `003b_tenant_personas.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `003c_user_invites.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `003d_user_personas.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `004_categories.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `005_menu_items.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `006_tables_areas.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `007_customizations.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `008_table_sessions.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `009_tabs.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `009_tags.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `010_orders.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `011_order_items.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `012_kds.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |
| `013_landing_page.sql` | ✅ OK | INSERT real usa `ON CONFLICT` (há exemplo comentado sem) |
| `014_payments.sql` | ✅ OK | Todos os INSERTs usam `ON CONFLICT (id) DO UPDATE` |

---

## 📝 Padrão Usado

Todos os fixtures seguem o padrão:

```sql
INSERT INTO table_name (id, ...)
VALUES (...)
ON CONFLICT (id) DO UPDATE SET
    column1 = EXCLUDED.column1,
    column2 = EXCLUDED.column2,
    ...
    updated_at = NOW();
```

---

## ⚠️ Observações

### UPDATEs Diretos

Alguns fixtures usam `UPDATE` direto (não precisam de `ON CONFLICT`):

- `008_table_sessions.sql`: Atualiza status de mesas após criar sessões
  - Exemplo: `UPDATE tables SET status = 'occupied' WHERE id = '...'`
  - ✅ Correto: UPDATE não precisa de ON CONFLICT

### Exemplos Comentados

- `013_landing_page.sql`: Contém exemplo comentado de INSERT para testimonials
  - ✅ Não é problema: está comentado e é apenas um exemplo

---

## ✅ Conclusão

**Todos os fixtures estão corretos!** 

Todos os INSERTs reais usam `ON CONFLICT` para garantir que múltiplos reloads não criem duplicatas. O sistema está preparado para executar os fixtures múltiplas vezes sem problemas.

---

**Última atualização:** 14/01/2026
