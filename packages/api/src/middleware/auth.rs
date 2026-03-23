//! Cookie-based Authentication Middleware
//!
//! Provides `extract_auth()` and cookie helpers for server functions.
//! Uses `dioxus::fullstack::FullstackContext` to access request/response headers.

use dioxus::prelude::ServerFnError;

use crate::functions::auth::AuthContext;

/// Parse session token from Cookie header value string
pub fn parse_session_cookie(cookie_header: &str) -> Option<String> {
    for part in cookie_header.split(';') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix("session=") {
            let token = value.trim().to_string();
            if !token.is_empty() {
                return Some(token);
            }
        }
    }
    None
}

/// Extract authentication context from the current request's session cookie.
///
/// Reads the `session` cookie from the Axum request context provided by Dioxus
/// fullstack. No token parameter needed — the browser sends the cookie automatically.
///
/// # Usage
///
/// ```rust
/// #[server]
/// pub async fn my_protected_function(data: String) -> Result<SomeType, ServerFnError> {
///     let auth = extract_auth().await?;
///     // auth.user_id, auth.tenant_id, auth.role are available
/// }
/// ```
pub async fn extract_auth() -> Result<AuthContext, ServerFnError> {
    use dioxus::fullstack::FullstackContext;

    let ctx = FullstackContext::current()
        .ok_or_else(|| ServerFnError::new("Sem contexto de requisição"))?;

    let token = {
        let parts = ctx.parts_mut();
        let cookie_header = parts
            .headers
            .get("cookie")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        parse_session_cookie(cookie_header)
    };

    let token = token.ok_or_else(|| ServerFnError::new("Não autenticado"))?;

    crate::functions::auth::validate_auth(&token).await
}

/// Set a session cookie on the response.
///
/// Called after successful login to persist the JWT as a browser cookie.
/// Uses HttpOnly flag to prevent XSS token theft.
pub fn set_session_cookie(token: &str, max_age_seconds: i64) -> Result<(), ServerFnError> {
    use axum::http::{HeaderValue, header::SET_COOKIE};
    use dioxus::fullstack::FullstackContext;

    let ctx = FullstackContext::current()
        .ok_or_else(|| ServerFnError::new("Sem contexto de resposta"))?;

    let cookie_value = format!(
        "session={}; Path=/; SameSite=Lax; HttpOnly; Max-Age={}",
        token, max_age_seconds
    );

    let header_value = HeaderValue::from_str(&cookie_value)
        .map_err(|_| ServerFnError::new("Falha ao criar cookie"))?;

    ctx.add_response_header(SET_COOKIE, header_value);

    Ok(())
}

/// Clear the session cookie (logout).
pub fn clear_session_cookie() -> Result<(), ServerFnError> {
    use axum::http::{HeaderValue, header::SET_COOKIE};
    use dioxus::fullstack::FullstackContext;

    let ctx = FullstackContext::current()
        .ok_or_else(|| ServerFnError::new("Sem contexto de resposta"))?;

    ctx.add_response_header(
        SET_COOKIE,
        HeaderValue::from_static("session=; Path=/; HttpOnly; Max-Age=0"),
    );

    Ok(())
}

/// Extract JWT from an `Authorization: Bearer <token>` header.
///
/// Used by REST API endpoints and mobile clients. Returns the raw token
/// string if present and properly formatted, or `None` otherwise.
pub fn extract_bearer_token(authorization_header: Option<&str>) -> Option<String> {
    let header = authorization_header?;
    let token = header.strip_prefix("Bearer ")?;
    let token = token.trim();
    if token.is_empty() { None } else { Some(token.to_string()) }
}

/// Extract and validate auth context from a `Bearer` token in an Axum request.
///
/// For use in REST handlers (Fase 3). Pass the value of the `Authorization` header.
/// ```rust
/// async fn my_handler(
///     headers: HeaderMap,
///     State(state): State<AppState>,
/// ) -> Result<...> {
///     let auth = extract_auth_from_bearer(
///         headers.get("authorization").and_then(|v| v.to_str().ok())
///     ).await?;
///     // ...
/// }
/// ```
pub async fn extract_auth_from_bearer(authorization: Option<&str>) -> Result<crate::functions::auth::AuthContext, ServerFnError> {
    let token = extract_bearer_token(authorization)
        .ok_or_else(|| ServerFnError::new("Não autenticado — token Bearer ausente"))?;

    crate::functions::auth::validate_auth(&token).await
}

/// Read session token from the current request context.
pub fn read_session_token() -> Option<String> {
    use dioxus::fullstack::FullstackContext;

    let ctx = FullstackContext::current()?;
    let parts = ctx.parts_mut();
    let cookie_header = parts
        .headers
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    parse_session_cookie(cookie_header)
}
