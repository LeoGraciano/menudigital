use std::env;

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
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            jwt_access_expires_in: env::var("JWT_ACCESS_EXPIRES_IN")
                .unwrap_or_else(|_| "900".to_string())
                .parse()
                .unwrap_or(900),
            jwt_refresh_expires_in: env::var("JWT_REFRESH_EXPIRES_IN")
                .unwrap_or_else(|_| "604800".to_string())
                .parse()
                .unwrap_or(604800),
            storage_path: env::var("STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string()),
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
        }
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
