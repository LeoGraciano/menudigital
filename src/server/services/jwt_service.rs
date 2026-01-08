//! JWT Service
//!
//! Gerencia tokens JWT para autenticacao de usuarios e acesso publico.
//!
//! Tipos de token:
//! - access: Token de acesso para usuarios autenticados (funcionarios)
//! - refresh: Token de refresh para renovar access token
//! - public: Token de acesso publico para clientes (via QR Code)
//!
//! Tempos de expiracao variam por role/persona:
//! - Admin/Manager: 15min access, 7 dias refresh (seguranca)
//! - Waiter/Reception/Cashier: 8h access, 7 dias refresh (turno)
//! - Kitchen/Bar/Expeditor (KDS): 24h access, 30 dias refresh (painel fixo)

use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::server::config::{Config, JwtExpirationConfig};
use crate::server::error::{AppError, AppResult};

/// Claims para tokens de acesso publico (cliente via QR Code)
#[derive(Debug, Serialize, Deserialize)]
pub struct PublicAccessClaims {
    /// Tipo de acesso: "table" ou "tab"
    pub access_type: String,
    /// ID do tenant
    pub tenant_id: Uuid,
    /// ID da unit
    pub unit_id: Uuid,
    /// ID da mesa ou comanda
    pub resource_id: Uuid,
    /// Hash do QR code
    pub qr_hash: String,
    /// Expiracao (timestamp)
    pub exp: i64,
    /// Emitido em (timestamp)
    pub iat: i64,
}

/// Claims para tokens de usuario (funcionario)
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// ID do usuario
    pub sub: Uuid,
    /// ID do tenant (None para super_admin)
    pub tenant_id: Option<Uuid>,
    /// ID da unit (se restrito a unit)
    pub unit_id: Option<Uuid>,
    /// Role do usuario
    pub role: String,
    /// Tipo de token: "access" ou "refresh"
    pub token_type: String,
    /// Expiracao (timestamp)
    pub exp: i64,
    /// Emitido em (timestamp)
    pub iat: i64,
}

// ============================================================================
// Tokens de Usuario (Funcionario)
// ============================================================================

/// Gera access token com expiracao padrao (legacy - usa config default)
pub fn generate_access_token(
    config: &Config,
    user_id: Uuid,
    tenant_id: Option<Uuid>,
    role: &str,
) -> AppResult<String> {
    generate_access_token_with_unit(config, user_id, tenant_id, None, role)
}

/// Gera access token com unit_id (legacy - usa config default)
pub fn generate_access_token_with_unit(
    config: &Config,
    user_id: Uuid,
    tenant_id: Option<Uuid>,
    unit_id: Option<Uuid>,
    role: &str,
) -> AppResult<String> {
    let exp_config = JwtExpirationConfig {
        access_expires_in: config.jwt_access_expires_in,
        refresh_expires_in: config.jwt_refresh_expires_in,
    };
    generate_access_token_with_expiration(config, user_id, tenant_id, unit_id, role, &exp_config)
}

/// Gera access token com expiracao customizada baseada em role/persona
pub fn generate_access_token_with_expiration(
    config: &Config,
    user_id: Uuid,
    tenant_id: Option<Uuid>,
    unit_id: Option<Uuid>,
    role: &str,
    exp_config: &JwtExpirationConfig,
) -> AppResult<String> {
    let now = Utc::now();
    let exp = now + Duration::seconds(exp_config.access_expires_in);

    let claims = Claims {
        sub: user_id,
        tenant_id,
        unit_id,
        role: role.to_string(),
        token_type: "access".to_string(),
        exp: exp.timestamp(),
        iat: now.timestamp(),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate access token: {}", e)))
}

/// Gera refresh token com expiracao padrao (legacy)
pub fn generate_refresh_token(
    config: &Config,
    user_id: Uuid,
    tenant_id: Option<Uuid>,
    role: &str,
) -> AppResult<String> {
    let exp_config = JwtExpirationConfig {
        access_expires_in: config.jwt_access_expires_in,
        refresh_expires_in: config.jwt_refresh_expires_in,
    };
    generate_refresh_token_with_expiration(config, user_id, tenant_id, role, &exp_config)
}

/// Gera refresh token com expiracao customizada baseada em role/persona
pub fn generate_refresh_token_with_expiration(
    config: &Config,
    user_id: Uuid,
    tenant_id: Option<Uuid>,
    role: &str,
    exp_config: &JwtExpirationConfig,
) -> AppResult<String> {
    let now = Utc::now();
    let exp = now + Duration::seconds(exp_config.refresh_expires_in);

    let claims = Claims {
        sub: user_id,
        tenant_id,
        unit_id: None,
        role: role.to_string(),
        token_type: "refresh".to_string(),
        exp: exp.timestamp(),
        iat: now.timestamp(),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate refresh token: {}", e)))
}

pub fn verify_token(config: &Config, token: &str) -> AppResult<Claims> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| AppError::Unauthorized(format!("Invalid token: {}", e)))?;

    Ok(token_data.claims)
}

/// Verify JWT token with just the secret (for WebSocket authentication)
pub fn verify_jwt_with_secret(token: &str, secret: &str) -> AppResult<Claims> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| AppError::Unauthorized(format!("Invalid token: {}", e)))?;

    // Only allow access tokens
    if token_data.claims.token_type != "access" {
        return Err(AppError::Unauthorized("Invalid token type".to_string()));
    }

    Ok(token_data.claims)
}

pub fn verify_access_token(config: &Config, token: &str) -> AppResult<Claims> {
    let claims = verify_token(config, token)?;

    if claims.token_type != "access" {
        return Err(AppError::Unauthorized("Invalid token type".to_string()));
    }

    Ok(claims)
}

pub fn verify_refresh_token(config: &Config, token: &str) -> AppResult<Claims> {
    let claims = verify_token(config, token)?;

    if claims.token_type != "refresh" {
        return Err(AppError::Unauthorized("Invalid token type".to_string()));
    }

    Ok(claims)
}

// ============================================================================
// Tokens de Acesso Publico (Cliente via QR Code)
// ============================================================================

/// Gera token de acesso publico para cliente
pub fn generate_public_access_token(
    config: &Config,
    claims: &PublicAccessClaims,
) -> AppResult<String> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate public access token: {}", e)))
}

/// Verifica token de acesso publico
pub fn verify_public_access_token(config: &Config, token: &str) -> AppResult<PublicAccessClaims> {
    let token_data = decode::<PublicAccessClaims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| AppError::Unauthorized(format!("Invalid public access token: {}", e)))?;

    Ok(token_data.claims)
}

// ============================================================================
// Validacao de Contexto
// ============================================================================

/// Verifica se o usuario tem acesso ao tenant especificado
pub fn validate_tenant_access(claims: &Claims, tenant_id: Uuid) -> AppResult<()> {
    // Super admin tem acesso a tudo
    if claims.role == "super_admin" {
        return Ok(());
    }

    // Outros usuarios devem pertencer ao tenant
    if claims.tenant_id != Some(tenant_id) {
        return Err(AppError::Forbidden(
            "Voce nao tem acesso a este estabelecimento".to_string(),
        ));
    }

    Ok(())
}

/// Verifica se o usuario tem acesso a unit especificada
pub fn validate_unit_access(claims: &Claims, tenant_id: Uuid, unit_id: Uuid) -> AppResult<()> {
    // Primeiro valida acesso ao tenant
    validate_tenant_access(claims, tenant_id)?;

    // Super admin e tenant_admin tem acesso a todas units
    if claims.role == "super_admin" || claims.role == "tenant_admin" {
        return Ok(());
    }

    // Se usuario nao tem unit_id definido, tem acesso a todas do tenant
    if claims.unit_id.is_none() {
        return Ok(());
    }

    // Verifica se esta na unit correta
    if claims.unit_id != Some(unit_id) {
        return Err(AppError::Forbidden(
            "Voce nao tem acesso a esta unidade".to_string(),
        ));
    }

    Ok(())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> Config {
        Config {
            database_url: "postgres://test:test@localhost/test".to_string(),
            jwt_secret: "test_secret_key_for_jwt_testing_purposes_only".to_string(),
            jwt_access_expires_in: 900,
            jwt_refresh_expires_in: 604800,
            storage_path: "./storage".to_string(),
            host: "localhost".to_string(),
            port: 8080,
        }
    }

    mod access_token {
        use super::*;

        #[test]
        fn test_generate_and_verify() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());

            let token = generate_access_token(&config, user_id, tenant_id, "manager").unwrap();
            let claims = verify_access_token(&config, &token).unwrap();

            assert_eq!(claims.sub, user_id);
            assert_eq!(claims.tenant_id, tenant_id);
            assert_eq!(claims.role, "manager");
            assert_eq!(claims.token_type, "access");
        }

        #[test]
        fn test_with_unit_id() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());
            let unit_id = Some(Uuid::new_v4());

            let token =
                generate_access_token_with_unit(&config, user_id, tenant_id, unit_id, "employee")
                    .unwrap();
            let claims = verify_access_token(&config, &token).unwrap();

            assert_eq!(claims.sub, user_id);
            assert_eq!(claims.tenant_id, tenant_id);
            assert_eq!(claims.unit_id, unit_id);
            assert_eq!(claims.role, "employee");
        }

        #[test]
        fn test_super_admin_no_tenant() {
            let config = test_config();
            let user_id = Uuid::new_v4();

            let token = generate_access_token(&config, user_id, None, "super_admin").unwrap();
            let claims = verify_access_token(&config, &token).unwrap();

            assert_eq!(claims.sub, user_id);
            assert_eq!(claims.tenant_id, None);
            assert_eq!(claims.role, "super_admin");
        }

        #[test]
        fn test_invalid_token() {
            let config = test_config();
            let result = verify_access_token(&config, "invalid_token");
            assert!(result.is_err());
        }

        #[test]
        fn test_wrong_secret() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let token = generate_access_token(&config, user_id, None, "manager").unwrap();

            let wrong_config = Config {
                jwt_secret: "wrong_secret".to_string(),
                ..test_config()
            };
            let result = verify_access_token(&wrong_config, &token);
            assert!(result.is_err());
        }

        #[test]
        fn test_refresh_token_rejected_as_access() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());

            let refresh_token =
                generate_refresh_token(&config, user_id, tenant_id, "manager").unwrap();
            let result = verify_access_token(&config, &refresh_token);
            assert!(result.is_err());
        }
    }

    mod refresh_token {
        use super::*;

        #[test]
        fn test_generate_and_verify() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());

            let token = generate_refresh_token(&config, user_id, tenant_id, "manager").unwrap();
            let claims = verify_refresh_token(&config, &token).unwrap();

            assert_eq!(claims.sub, user_id);
            assert_eq!(claims.tenant_id, tenant_id);
            assert_eq!(claims.role, "manager");
            assert_eq!(claims.token_type, "refresh");
        }

        #[test]
        fn test_access_token_rejected_as_refresh() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());

            let access_token =
                generate_access_token(&config, user_id, tenant_id, "manager").unwrap();
            let result = verify_refresh_token(&config, &access_token);
            assert!(result.is_err());
        }
    }

    mod public_access_token {
        use super::*;

        #[test]
        fn test_generate_and_verify() {
            let config = test_config();
            let tenant_id = Uuid::new_v4();
            let unit_id = Uuid::new_v4();
            let resource_id = Uuid::new_v4();

            let claims = PublicAccessClaims {
                access_type: "table".to_string(),
                tenant_id,
                unit_id,
                resource_id,
                qr_hash: "abc123".to_string(),
                exp: (chrono::Utc::now() + chrono::Duration::hours(24)).timestamp(),
                iat: chrono::Utc::now().timestamp(),
            };

            let token = generate_public_access_token(&config, &claims).unwrap();
            let verified = verify_public_access_token(&config, &token).unwrap();

            assert_eq!(verified.access_type, "table");
            assert_eq!(verified.tenant_id, tenant_id);
            assert_eq!(verified.unit_id, unit_id);
            assert_eq!(verified.resource_id, resource_id);
            assert_eq!(verified.qr_hash, "abc123");
        }

        #[test]
        fn test_invalid_token() {
            let config = test_config();
            let result = verify_public_access_token(&config, "invalid_token");
            assert!(result.is_err());
        }
    }

    mod validate_tenant_access {
        use super::*;

        #[test]
        fn test_super_admin_has_access_to_any_tenant() {
            let tenant_id = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: None,
                unit_id: None,
                role: "super_admin".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_tenant_access(&claims, tenant_id).is_ok());
        }

        #[test]
        fn test_user_has_access_to_own_tenant() {
            let tenant_id = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: Some(tenant_id),
                unit_id: None,
                role: "manager".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_tenant_access(&claims, tenant_id).is_ok());
        }

        #[test]
        fn test_user_denied_access_to_other_tenant() {
            let user_tenant = Uuid::new_v4();
            let other_tenant = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: Some(user_tenant),
                unit_id: None,
                role: "manager".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_tenant_access(&claims, other_tenant).is_err());
        }
    }

    mod validate_unit_access {
        use super::*;

        #[test]
        fn test_super_admin_has_access_to_any_unit() {
            let tenant_id = Uuid::new_v4();
            let unit_id = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: None,
                unit_id: None,
                role: "super_admin".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_unit_access(&claims, tenant_id, unit_id).is_ok());
        }

        #[test]
        fn test_tenant_admin_has_access_to_all_units() {
            let tenant_id = Uuid::new_v4();
            let unit_id = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: Some(tenant_id),
                unit_id: None,
                role: "tenant_admin".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_unit_access(&claims, tenant_id, unit_id).is_ok());
        }

        #[test]
        fn test_user_without_unit_has_access_to_all_tenant_units() {
            let tenant_id = Uuid::new_v4();
            let unit_id = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: Some(tenant_id),
                unit_id: None, // No specific unit
                role: "manager".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_unit_access(&claims, tenant_id, unit_id).is_ok());
        }

        #[test]
        fn test_user_has_access_to_own_unit() {
            let tenant_id = Uuid::new_v4();
            let unit_id = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: Some(tenant_id),
                unit_id: Some(unit_id),
                role: "employee".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_unit_access(&claims, tenant_id, unit_id).is_ok());
        }

        #[test]
        fn test_user_denied_access_to_other_unit() {
            let tenant_id = Uuid::new_v4();
            let user_unit = Uuid::new_v4();
            let other_unit = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: Some(tenant_id),
                unit_id: Some(user_unit),
                role: "employee".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            assert!(validate_unit_access(&claims, tenant_id, other_unit).is_err());
        }

        #[test]
        fn test_user_denied_access_to_other_tenant_unit() {
            let user_tenant = Uuid::new_v4();
            let other_tenant = Uuid::new_v4();
            let unit_id = Uuid::new_v4();
            let claims = Claims {
                sub: Uuid::new_v4(),
                tenant_id: Some(user_tenant),
                unit_id: None,
                role: "manager".to_string(),
                token_type: "access".to_string(),
                exp: 0,
                iat: 0,
            };

            // Should fail on tenant access check
            assert!(validate_unit_access(&claims, other_tenant, unit_id).is_err());
        }
    }

    mod verify_jwt_with_secret {
        use super::*;

        #[test]
        fn test_verify_access_token() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());

            let token = generate_access_token(&config, user_id, tenant_id, "manager").unwrap();
            let claims = verify_jwt_with_secret(&token, &config.jwt_secret).unwrap();

            assert_eq!(claims.sub, user_id);
            assert_eq!(claims.tenant_id, tenant_id);
        }

        #[test]
        fn test_reject_refresh_token() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());

            let token = generate_refresh_token(&config, user_id, tenant_id, "manager").unwrap();
            let result = verify_jwt_with_secret(&token, &config.jwt_secret);
            assert!(result.is_err());
        }
    }

    mod expiration_config {
        use super::*;

        #[test]
        fn test_custom_expiration() {
            let config = test_config();
            let user_id = Uuid::new_v4();
            let tenant_id = Some(Uuid::new_v4());

            let exp_config = JwtExpirationConfig {
                access_expires_in: 3600,   // 1 hour
                refresh_expires_in: 86400, // 1 day
            };

            let token = generate_access_token_with_expiration(
                &config,
                user_id,
                tenant_id,
                None,
                "manager",
                &exp_config,
            )
            .unwrap();

            let claims = verify_access_token(&config, &token).unwrap();

            // Token should be valid
            assert_eq!(claims.sub, user_id);

            // Expiration should be approximately 1 hour from now
            let now = chrono::Utc::now().timestamp();
            let exp_diff = claims.exp - now;
            assert!(exp_diff > 3500 && exp_diff <= 3600);
        }
    }
}
