use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::error::AppError;
use crate::middleware::auth::AuthUser;
use crate::routes::AppState;

#[derive(Debug, Clone)]
pub struct TenantContext {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub role: String,
}

impl FromRequestParts<AppState> for TenantContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // AuthUser já verifica se o tenant está ativo (retorna 404 se não estiver)
        let auth_user = AuthUser::from_request_parts(parts, state).await?;

        let tenant_id = auth_user
            .tenant_id
            .ok_or_else(|| AppError::Forbidden("No tenant associated with user".to_string()))?;

        Ok(TenantContext {
            tenant_id,
            user_id: auth_user.user_id,
            role: auth_user.role,
        })
    }
}

impl TenantContext {
    pub fn is_admin(&self) -> bool {
        self.role == "tenant_admin" || self.role == "super_admin"
    }

    pub fn is_manager(&self) -> bool {
        self.is_admin() || self.role == "manager"
    }

    pub fn can_manage_menu(&self) -> bool {
        self.is_manager()
    }

    pub fn can_manage_orders(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin" | "tenant_admin" | "manager" | "waiter" | "kitchen" | "cashier"
        )
    }

    pub fn can_manage_users(&self) -> bool {
        self.is_admin()
    }
}
