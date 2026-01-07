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
