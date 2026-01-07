//! Authentication Middleware for Dioxus Fullstack
//!
//! Provides authentication utilities for server functions.
//! In Dioxus Fullstack, we extract auth from cookies using server context.

use uuid::Uuid;

use crate::server::error::AppError;
use crate::server::services::jwt_service;

/// Verify JWT token with just the secret (for WebSocket authentication)
/// Returns the claims if valid
pub fn verify_jwt(token: &str, secret: &str) -> Result<jwt_service::Claims, AppError> {
    jwt_service::verify_jwt_with_secret(token, secret)
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub role: String,
}

impl AuthUser {
    /// Create AuthUser from JWT claims
    pub fn from_claims(claims: jwt_service::Claims) -> Self {
        Self {
            user_id: claims.sub,
            tenant_id: claims.tenant_id,
            unit_id: claims.unit_id,
            role: claims.role,
        }
    }

    /// Verifica se é super admin
    pub fn is_super_admin(&self) -> bool {
        self.role == "super_admin"
    }

    /// Verifica se é staff admin
    pub fn is_staff_admin(&self) -> bool {
        self.role == "staff_admin"
    }

    /// Verifica se é usuário de plataforma (super_admin ou staff_admin)
    pub fn is_platform_user(&self) -> bool {
        matches!(self.role.as_str(), "super_admin" | "staff_admin")
    }

    /// Verifica se é tenant admin ou superior
    pub fn is_tenant_admin(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin" | "staff_admin" | "tenant_admin"
        )
    }

    /// Verifica se é manager ou superior
    pub fn is_manager(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin" | "staff_admin" | "tenant_admin" | "manager"
        )
    }

    /// Verifica se é cashier ou superior
    pub fn is_cashier(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin" | "staff_admin" | "tenant_admin" | "manager" | "cashier"
        )
    }

    /// Verifica se é staff (funcionário, garçom, caixa, cozinha ou superior)
    pub fn is_staff(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin"
                | "staff_admin"
                | "tenant_admin"
                | "manager"
                | "employee"
                | "waiter"
                | "cashier"
                | "kitchen"
        )
    }

    /// Verifica se pode gerenciar usuários
    pub fn can_manage_users(&self) -> bool {
        self.is_manager()
    }

    /// Requer ser super admin ou retorna erro
    pub fn require_super_admin(&self) -> Result<(), AppError> {
        if self.is_super_admin() {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Acesso restrito a administradores da plataforma".to_string(),
            ))
        }
    }

    /// Requer ser tenant admin ou retorna erro
    pub fn require_tenant_admin(&self) -> Result<(), AppError> {
        if self.is_tenant_admin() {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Acesso restrito a administradores do estabelecimento".to_string(),
            ))
        }
    }

    /// Requer ser manager ou retorna erro
    pub fn require_manager(&self) -> Result<(), AppError> {
        if self.is_manager() {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Acesso restrito a gerentes".to_string(),
            ))
        }
    }

    /// Requer ser cashier ou retorna erro
    pub fn require_cashier(&self) -> Result<(), AppError> {
        if self.is_cashier() {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Acesso restrito a caixas ou superior".to_string(),
            ))
        }
    }

    /// Requer ser staff ou retorna erro
    pub fn require_staff(&self) -> Result<(), AppError> {
        if self.is_staff() {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Acesso restrito a funcionários".to_string(),
            ))
        }
    }

    /// Requer ter tenant_id ou retorna erro
    pub fn require_tenant_id(&self) -> Result<Uuid, AppError> {
        self.tenant_id.ok_or_else(|| {
            AppError::Forbidden("Usuário não está vinculado a um estabelecimento".to_string())
        })
    }

    /// Verifica se tem acesso ao tenant especificado
    pub fn has_tenant_access(&self, tenant_id: Uuid) -> bool {
        self.is_super_admin() || self.tenant_id == Some(tenant_id)
    }

    /// Verifica se tem acesso à unit especificada
    pub fn has_unit_access(&self, unit_id: Uuid) -> bool {
        // Super admin e tenant admin têm acesso a todas as units
        if self.is_tenant_admin() {
            return true;
        }
        // Se não tem unit_id definido, tem acesso a todas do tenant
        if self.unit_id.is_none() {
            return true;
        }
        // Verifica se é a unit do usuário
        self.unit_id == Some(unit_id)
    }

    /// Determina se o usuário pode ver entidades inativas
    /// Admins veem tudo, funcionários só veem ativos por padrão
    pub fn can_see_inactive(&self) -> bool {
        self.is_tenant_admin()
    }
}

// NOTE: Authentication in server functions is done by passing access_token as a parameter.
// The current pattern is:
//   #[server(GetCurrentUser)]
//   pub async fn get_current_user(access_token: String) -> Result<...>
//
// For future improvement, we could implement automatic token extraction from cookies
// using Dioxus 0.7's server function middleware when the API stabilizes.
