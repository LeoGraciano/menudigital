use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::CookieJar;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::repositories::tenant_repository;
use crate::routes::AppState;
use crate::services::jwt_service;

/// Verify JWT token with just the secret (for WebSocket authentication)
/// Returns the claims if valid
pub fn verify_jwt(token: &str, secret: &str) -> AppResult<jwt_service::Claims> {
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

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Unauthorized("Failed to extract cookies".to_string()))?;

        let access_token = jar
            .get("access_token")
            .map(|c| c.value().to_string())
            .ok_or_else(|| AppError::Unauthorized("Access token not found".to_string()))?;

        let claims = jwt_service::verify_access_token(&state.config, &access_token)?;

        // Verificar se o tenant está ativo para usuários operacionais
        // - super_admin/staff_admin: Usuários de plataforma, não têm tenant_id
        // - tenant_admin: Pode acessar mesmo com tenant suspenso (ver relatórios, situação da conta)
        // - Outros roles: NÃO podem acessar se tenant estiver suspenso (são funcionários operacionais)
        if let Some(tenant_id) = claims.tenant_id {
            // tenant_admin pode acessar mesmo com tenant suspenso
            let is_tenant_admin = claims.role == "tenant_admin";

            if !is_tenant_admin {
                let is_active = tenant_repository::is_active(&state.pool, tenant_id).await?;
                if !is_active {
                    // IMPORTANTE: Retorna 404 genérico - NUNCA revelar que o tenant
                    // está suspenso/cancelado. Cliente não precisa saber o motivo.
                    return Err(AppError::NotFound("Resource not found".to_string()));
                }
            }
        }

        Ok(AuthUser {
            user_id: claims.sub,
            tenant_id: claims.tenant_id,
            unit_id: claims.unit_id,
            role: claims.role,
        })
    }
}
