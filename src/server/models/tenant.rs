use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum BusinessType {
    Restaurant,
    Bar,
    Pub,
    Hybrid,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum BillingType {
    PerUnit,
    PerOrder,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum PaymentMode {
    Manual,
    Integrated,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum TenantStatus {
    Active,
    Suspended,
    Cancelled,
    Trial,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Tenant {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub business_type: String,
    pub cnpj: Option<String>,
    pub contact_email: String,
    pub phone: Option<String>,
    pub logo_url: Option<String>,
    pub settings: Option<serde_json::Value>,
    pub subscription_plan: String,
    pub billing_type: String,
    pub payment_mode: String,
    pub default_language: String,
    pub supported_languages: Option<serde_json::Value>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTenantRequest {
    pub slug: String,
    pub name: String,
    pub business_type: String,
    pub cnpj: Option<String>,
    pub contact_email: String,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TenantResponse {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub business_type: String,
    pub contact_email: String,
    pub phone: Option<String>,
    pub logo_url: Option<String>,
    pub subscription_plan: String,
    pub status: String,
}

impl From<Tenant> for TenantResponse {
    fn from(tenant: Tenant) -> Self {
        Self {
            id: tenant.id,
            slug: tenant.slug,
            name: tenant.name,
            business_type: tenant.business_type,
            contact_email: tenant.contact_email,
            phone: tenant.phone,
            logo_url: tenant.logo_url,
            subscription_plan: tenant.subscription_plan,
            status: tenant.status,
        }
    }
}
