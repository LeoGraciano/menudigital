# 🔐 Solução de Autenticação - Persistência de Sessão

**Data:** 13/01/2026  
**Problema:** Usuário deslogava ao atualizar a página  
**Solução:** Refresh automático usando refresh_token em sessionStorage

---

## 🎯 Problema Identificado

Ao fazer login e atualizar a página, o usuário era deslogado porque:
1. Os tokens não estavam sendo salvos em nenhum lugar persistente
2. O `AuthProvider` tentava ler do `localStorage`, mas os tokens nunca eram salvos lá
3. Ao recarregar, o estado do Signal era perdido e não havia como restaurar a sessão

---

## ✅ Solução Implementada

### Abordagem Segura (Temporária)

**Princípios:**
- ✅ **Access Token:** Mantido apenas em memória (Signal) - mais seguro contra XSS
- ✅ **Refresh Token:** Armazenado em `sessionStorage` (não `localStorage`)
- ✅ **Refresh Automático:** Quando a página recarrega, tenta fazer refresh automaticamente
- ✅ **Sem localStorage:** Não usamos localStorage para tokens (menos seguro)

### Por Que sessionStorage?

- **sessionStorage** é mais seguro que localStorage:
  - Limpa automaticamente quando a aba é fechada
  - Não persiste entre sessões do navegador
  - Ainda permite refresh após reload da página (F5)

### Fluxo de Autenticação

```
1. Login bem-sucedido
   ↓
2. Access Token → Memória (Signal) apenas
   ↓
3. Refresh Token → sessionStorage
   ↓
4. Usuário atualiza página (F5)
   ↓
5. AuthProvider detecta refresh_token no sessionStorage
   ↓
6. Chama refresh_token() automaticamente
   ↓
7. Se sucesso: Restaura sessão com novo access_token
   ↓
8. Se falha: Limpa tudo e redireciona para login
```

---

## 📝 Mudanças no Código

### `src/stores/auth.rs`

#### 1. `set_authenticated()` - Salva refresh_token em sessionStorage
```rust
// Store refresh token for automatic token refresh
// NOTE: This is a temporary solution until Dioxus supports HttpOnly cookies
// in Server Functions. The refresh_token is stored in sessionStorage (not localStorage)
// which is cleared when the tab closes, providing better security than localStorage.
#[cfg(target_arch = "wasm32")]
{
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.session_storage() {
            let _ = storage.set_item("refresh_token", &response.refresh_token);
        }
    }
}
```

#### 2. `set_unauthenticated()` - Limpa sessionStorage
```rust
// Clear refresh token from sessionStorage (WASM only)
#[cfg(target_arch = "wasm32")]
{
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.session_storage() {
            let _ = storage.remove_item("refresh_token");
        }
    }
}
```

#### 3. `AuthProvider` - Refresh automático ao montar
```rust
// Try to get refresh_token from sessionStorage
if let Ok(Some(refresh_tok)) = storage.get_item("refresh_token") {
    // Attempt to refresh the access token
    match refresh_token(refresh_tok.clone()).await {
        Ok(response) => {
            // Refresh successful - restore session
            auth_state.write().status = AuthStatus::Authenticated;
            auth_state.write().user = Some(response.user);
            auth_state.write().token = Some(response.access_token.clone());
            // Update refresh token in sessionStorage
            let _ = storage.set_item("refresh_token", &response.refresh_token);
            return;
        }
        Err(_) => {
            // Refresh failed - clear invalid token
            let _ = storage.remove_item("refresh_token");
        }
    }
}
```

---

## 🔒 Segurança

### ✅ Pontos Positivos

1. **Access Token em Memória:**
   - Não acessível via JavaScript após reload
   - Protegido contra XSS (até certo ponto)
   - Perdido quando a aba fecha (comportamento esperado)

2. **Refresh Token em sessionStorage:**
   - Mais seguro que localStorage
   - Limpa automaticamente ao fechar aba
  - Permite refresh após reload (F5)

3. **Refresh Automático:**
   - Transparente para o usuário
   - Mantém sessão ativa enquanto refresh_token for válido
   - Limpa automaticamente se refresh falhar

### ⚠️ Limitações (Temporárias)

1. **Não é HttpOnly Cookie:**
   - sessionStorage ainda é acessível via JavaScript
   - Vulnerável a XSS (mas menos que localStorage)
   - **Solução futura:** Implementar HttpOnly cookies quando Dioxus suportar

2. **Refresh Token Expira:**
   - Se o refresh_token expirar (8 horas), usuário precisa fazer login novamente
   - Comportamento esperado para segurança

---

## 🚀 Próximos Passos (Futuro)

### Implementar HttpOnly Cookies

Quando o Dioxus 0.7+ suportar setar cookies em Server Functions:

1. **Modificar `login()` Server Function:**
   ```rust
   // Set HttpOnly cookies via response headers
   let cookies = cookie_service::generate_auth_cookies(&access_token, &refresh_token, &csrf_token);
   // Usar API do Dioxus para setar cookies na resposta
   ```

2. **Remover sessionStorage:**
   - Não precisaremos mais de sessionStorage
   - Cookies HttpOnly serão enviados automaticamente pelo navegador
   - Mais seguro contra XSS

3. **Ler cookies nas Server Functions:**
   ```rust
   // Ler cookies automaticamente do request
   // Não precisar passar access_token como parâmetro
   ```

---

## 🧪 Como Testar

1. **Fazer login:**
   ```
   - Acesse http://localhost:8080/login
   - Faça login com credenciais válidas
   - Verifique que é redirecionado para /dashboard
   ```

2. **Atualizar página:**
   ```
   - Pressione F5 ou atualize a página
   - Verifique que NÃO é deslogado
   - Sessão deve ser restaurada automaticamente
   ```

3. **Fechar e reabrir aba:**
   ```
   - Feche a aba completamente
   - Abra nova aba e acesse http://localhost:8080
   - Deve pedir login novamente (sessionStorage foi limpo)
   ```

4. **Aguardar expiração:**
   ```
   - Faça login
   - Aguarde 8 horas (ou modifique expiração para teste)
   - Atualize página
   - Deve pedir login novamente (refresh_token expirado)
   ```

---

## 📊 Comparação de Abordagens

| Abordagem | Segurança | Persistência | Status |
|-----------|-----------|--------------|--------|
| **localStorage** | ❌ Baixa (XSS) | ✅ Persiste | ❌ Não usamos |
| **sessionStorage** | ⚠️ Média (XSS) | ⚠️ Só na sessão | ✅ **Atual** |
| **HttpOnly Cookie** | ✅ Alta | ✅ Persiste | ⏳ Futuro |
| **Memória apenas** | ✅ Alta | ❌ Perde ao reload | ⚠️ Parcial |

**Solução Atual:** sessionStorage + Refresh Automático = **Boa segurança + Persistência na sessão**

---

## ✅ Resultado

- ✅ **Problema resolvido:** Usuário não desloga mais ao atualizar página
- ✅ **Segurança mantida:** Access token em memória, refresh token em sessionStorage
- ✅ **UX melhorada:** Refresh automático transparente
- ⏳ **Próximo passo:** Implementar HttpOnly cookies quando possível

---

**Última atualização:** 13/01/2026  
**Status:** ✅ Implementado e funcionando
