use std::env;
use thiserror::Error;

/// Configuration errors
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Missing required environment variable: {0}")]
    MissingEnvVar(String),

    #[error("Invalid value for {var}: {message}")]
    InvalidValue { var: String, message: String },

    #[error("JWT_SECRET must be at least 32 bytes for security")]
    JwtSecretTooShort,
}

/// Configuracao de expiracao JWT por tipo de uso
///
/// Diferentes roles/personas tem diferentes necessidades:
/// - Admin/Manager: Token curto por seguranca (15min access, 7 dias refresh)
/// - Waiter/Reception: Token medio para turno de trabalho (8h access, 7 dias refresh)
/// - Kitchen/Bar/Expeditor (KDS): Token longo para paineis fixos (24h access, 30 dias refresh)
#[derive(Clone, Debug)]
pub struct JwtExpirationConfig {
    /// Access token em segundos
    pub access_expires_in: i64,
    /// Refresh token em segundos
    pub refresh_expires_in: i64,
}

impl JwtExpirationConfig {
    /// Default: 15 minutos access, 7 dias refresh
    pub fn default_admin() -> Self {
        Self {
            access_expires_in: 900,     // 15 minutos
            refresh_expires_in: 604800, // 7 dias
        }
    }

    /// Turno de trabalho: 8 horas access, 7 dias refresh
    pub fn shift_worker() -> Self {
        Self {
            access_expires_in: 28800,   // 8 horas
            refresh_expires_in: 604800, // 7 dias
        }
    }

    /// Painel KDS: 24 horas access, 30 dias refresh
    pub fn kds_display() -> Self {
        Self {
            access_expires_in: 86400,    // 24 horas
            refresh_expires_in: 2592000, // 30 dias
        }
    }
}

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    /// Default access token expiration (used when role-specific not defined)
    pub jwt_access_expires_in: i64,
    /// Default refresh token expiration (used when role-specific not defined)
    pub jwt_refresh_expires_in: i64,
    pub storage_path: String,
    pub host: String,
    pub port: u16,
}

impl Config {
    /// Load configuration from environment variables
    ///
    /// Required variables:
    /// - DATABASE_URL: PostgreSQL connection string
    /// - JWT_SECRET: Secret key for JWT signing (min 32 bytes)
    ///
    /// Optional variables with defaults:
    /// - JWT_ACCESS_EXPIRES_IN: Access token expiration in seconds (default: 900)
    /// - JWT_REFRESH_EXPIRES_IN: Refresh token expiration in seconds (default: 604800)
    /// - STORAGE_PATH: Path for file storage (default: "./storage")
    /// - HOST: Server host (default: "0.0.0.0")
    /// - PORT: Server port (default: 8080)
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = env::var("DATABASE_URL")
            .map_err(|_| ConfigError::MissingEnvVar("DATABASE_URL".to_string()))?;

        let jwt_secret = env::var("JWT_SECRET")
            .map_err(|_| ConfigError::MissingEnvVar("JWT_SECRET".to_string()))?;

        // Validate JWT secret length for security
        if jwt_secret.len() < 32 {
            return Err(ConfigError::JwtSecretTooShort);
        }

        let jwt_access_expires_in = env::var("JWT_ACCESS_EXPIRES_IN")
            .unwrap_or_else(|_| "900".to_string())
            .parse()
            .map_err(|_| ConfigError::InvalidValue {
                var: "JWT_ACCESS_EXPIRES_IN".to_string(),
                message: "must be a valid integer".to_string(),
            })?;

        let jwt_refresh_expires_in = env::var("JWT_REFRESH_EXPIRES_IN")
            .unwrap_or_else(|_| "604800".to_string())
            .parse()
            .map_err(|_| ConfigError::InvalidValue {
                var: "JWT_REFRESH_EXPIRES_IN".to_string(),
                message: "must be a valid integer".to_string(),
            })?;

        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .map_err(|_| ConfigError::InvalidValue {
                var: "PORT".to_string(),
                message: "must be a valid port number".to_string(),
            })?;

        Ok(Self {
            database_url,
            jwt_secret,
            jwt_access_expires_in,
            jwt_refresh_expires_in,
            storage_path: env::var("STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string()),
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port,
        })
    }

    /// Get JWT expiration config based on role and personas
    ///
    /// Prioridade:
    /// 1. Se tem persona KDS (kitchen, bar, expeditor) -> token longo
    /// 2. Se tem persona de atendimento (waiter, reception, cashier) -> token medio
    /// 3. Admin/Manager ou outros -> token curto (default)
    pub fn get_jwt_expiration_for_role(
        &self,
        role: &str,
        personas: &[String],
    ) -> JwtExpirationConfig {
        // Personas que usam painel KDS (token longo)
        let kds_personas = ["kitchen", "bar", "expeditor"];

        // Personas de atendimento (token medio)
        let shift_personas = ["waiter", "reception", "cashier"];

        // Verifica se tem alguma persona KDS
        if personas.iter().any(|p| kds_personas.contains(&p.as_str())) {
            return JwtExpirationConfig::kds_display();
        }

        // Verifica se tem alguma persona de atendimento
        if personas
            .iter()
            .any(|p| shift_personas.contains(&p.as_str()))
        {
            return JwtExpirationConfig::shift_worker();
        }

        // Roles que precisam de token curto por seguranca
        match role {
            "super_admin" | "staff_admin" | "tenant_admin" | "tenant_staff" | "manager" => {
                JwtExpirationConfig::default_admin()
            }
            // Employee sem persona especifica usa token de turno
            "employee" => JwtExpirationConfig::shift_worker(),
            // Fallback para config padrao
            _ => JwtExpirationConfig {
                access_expires_in: self.jwt_access_expires_in,
                refresh_expires_in: self.jwt_refresh_expires_in,
            },
        }
    }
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
            jwt_secret: "test_secret_that_is_at_least_32_bytes_long".to_string(),
            jwt_access_expires_in: 900,
            jwt_refresh_expires_in: 604800,
            storage_path: "./storage".to_string(),
            host: "localhost".to_string(),
            port: 8080,
        }
    }

    mod jwt_expiration_config {
        use super::*;

        #[test]
        fn test_default_admin() {
            let config = JwtExpirationConfig::default_admin();
            assert_eq!(config.access_expires_in, 900); // 15 minutes
            assert_eq!(config.refresh_expires_in, 604800); // 7 days
        }

        #[test]
        fn test_shift_worker() {
            let config = JwtExpirationConfig::shift_worker();
            assert_eq!(config.access_expires_in, 28800); // 8 hours
            assert_eq!(config.refresh_expires_in, 604800); // 7 days
        }

        #[test]
        fn test_kds_display() {
            let config = JwtExpirationConfig::kds_display();
            assert_eq!(config.access_expires_in, 86400); // 24 hours
            assert_eq!(config.refresh_expires_in, 2592000); // 30 days
        }
    }

    mod get_jwt_expiration_for_role {
        use super::*;

        #[test]
        fn test_kds_persona_gets_long_token() {
            let config = test_config();

            for persona in ["kitchen", "bar", "expeditor"] {
                let exp = config.get_jwt_expiration_for_role("employee", &[persona.to_string()]);
                assert_eq!(
                    exp.access_expires_in, 86400,
                    "KDS persona {} should get 24h token",
                    persona
                );
                assert_eq!(
                    exp.refresh_expires_in, 2592000,
                    "KDS persona {} should get 30d refresh",
                    persona
                );
            }
        }

        #[test]
        fn test_shift_persona_gets_medium_token() {
            let config = test_config();

            for persona in ["waiter", "reception", "cashier"] {
                let exp = config.get_jwt_expiration_for_role("employee", &[persona.to_string()]);
                assert_eq!(
                    exp.access_expires_in, 28800,
                    "Shift persona {} should get 8h token",
                    persona
                );
                assert_eq!(
                    exp.refresh_expires_in, 604800,
                    "Shift persona {} should get 7d refresh",
                    persona
                );
            }
        }

        #[test]
        fn test_admin_roles_get_short_token() {
            let config = test_config();

            for role in [
                "super_admin",
                "staff_admin",
                "tenant_admin",
                "tenant_staff",
                "manager",
            ] {
                let exp = config.get_jwt_expiration_for_role(role, &[]);
                assert_eq!(
                    exp.access_expires_in, 900,
                    "Admin role {} should get 15min token",
                    role
                );
                assert_eq!(
                    exp.refresh_expires_in, 604800,
                    "Admin role {} should get 7d refresh",
                    role
                );
            }
        }

        #[test]
        fn test_employee_without_persona_gets_shift_token() {
            let config = test_config();
            let exp = config.get_jwt_expiration_for_role("employee", &[]);
            assert_eq!(exp.access_expires_in, 28800); // 8 hours
            assert_eq!(exp.refresh_expires_in, 604800); // 7 days
        }

        #[test]
        fn test_kds_persona_takes_priority() {
            let config = test_config();
            // User with both waiter and kitchen personas should get KDS token
            let exp = config.get_jwt_expiration_for_role(
                "employee",
                &["waiter".to_string(), "kitchen".to_string()],
            );
            assert_eq!(exp.access_expires_in, 86400); // KDS: 24 hours
        }

        #[test]
        fn test_unknown_role_uses_default() {
            let config = test_config();
            let exp = config.get_jwt_expiration_for_role("unknown_role", &[]);
            assert_eq!(exp.access_expires_in, config.jwt_access_expires_in);
            assert_eq!(exp.refresh_expires_in, config.jwt_refresh_expires_in);
        }
    }

    mod config_error {
        use super::*;

        #[test]
        fn test_config_error_display() {
            let err = ConfigError::MissingEnvVar("DATABASE_URL".to_string());
            assert_eq!(
                err.to_string(),
                "Missing required environment variable: DATABASE_URL"
            );

            let err = ConfigError::JwtSecretTooShort;
            assert_eq!(
                err.to_string(),
                "JWT_SECRET must be at least 32 bytes for security"
            );
        }
    }
}
