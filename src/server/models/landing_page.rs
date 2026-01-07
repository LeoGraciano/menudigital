//! Landing Page Models
//!
//! Modelos para configurações da landing page e depoimentos.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// Landing Page Settings
// ============================================================================

/// Configurações globais da landing page
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LandingPageSettings {
    pub id: Uuid,

    // Contact Information
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub whatsapp_number: Option<String>,
    pub whatsapp_message: Option<String>,

    // Social Media Links
    pub social_instagram: Option<String>,
    pub social_facebook: Option<String>,
    pub social_twitter: Option<String>,
    pub social_linkedin: Option<String>,

    // Company Info
    pub company_name: Option<String>,
    pub company_cnpj: Option<String>,
    pub company_address: Option<String>,

    // Legal
    pub terms_url: Option<String>,
    pub privacy_policy_url: Option<String>,

    // Feature Flags
    pub show_whatsapp_button: Option<bool>,
    pub show_testimonials: Option<bool>,
    pub show_restaurants_catalog: Option<bool>,

    // Metadata
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Response DTO for landing page settings (public)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LandingPageSettingsResponse {
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub whatsapp_number: Option<String>,
    pub whatsapp_message: Option<String>,
    pub social_instagram: Option<String>,
    pub social_facebook: Option<String>,
    pub social_twitter: Option<String>,
    pub social_linkedin: Option<String>,
    pub company_name: String,
    pub show_whatsapp_button: bool,
    pub show_testimonials: bool,
    pub show_restaurants_catalog: bool,
}

impl From<LandingPageSettings> for LandingPageSettingsResponse {
    fn from(settings: LandingPageSettings) -> Self {
        Self {
            contact_email: settings.contact_email,
            contact_phone: settings.contact_phone,
            whatsapp_number: settings.whatsapp_number,
            whatsapp_message: settings.whatsapp_message,
            social_instagram: settings.social_instagram,
            social_facebook: settings.social_facebook,
            social_twitter: settings.social_twitter,
            social_linkedin: settings.social_linkedin,
            company_name: settings
                .company_name
                .unwrap_or_else(|| "Menu Digital".to_string()),
            show_whatsapp_button: settings.show_whatsapp_button.unwrap_or(false),
            show_testimonials: settings.show_testimonials.unwrap_or(true),
            show_restaurants_catalog: settings.show_restaurants_catalog.unwrap_or(true),
        }
    }
}

/// Request DTO for updating landing page settings (admin only)
#[derive(Debug, Deserialize)]
pub struct UpdateLandingPageSettingsRequest {
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub whatsapp_number: Option<String>,
    pub whatsapp_message: Option<String>,
    pub social_instagram: Option<String>,
    pub social_facebook: Option<String>,
    pub social_twitter: Option<String>,
    pub social_linkedin: Option<String>,
    pub company_name: Option<String>,
    pub company_cnpj: Option<String>,
    pub company_address: Option<String>,
    pub terms_url: Option<String>,
    pub privacy_policy_url: Option<String>,
    pub show_whatsapp_button: Option<bool>,
    pub show_testimonials: Option<bool>,
    pub show_restaurants_catalog: Option<bool>,
}

// ============================================================================
// Testimonials
// ============================================================================

/// Depoimento de cliente
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Testimonial {
    pub id: Uuid,
    pub quote: String,
    pub author_name: String,
    pub author_role: Option<String>,
    pub business_name: Option<String>,
    pub avatar_url: Option<String>,
    pub rating: Option<i16>,
    pub display_order: Option<i32>,
    pub is_active: Option<bool>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Response DTO for testimonial (public)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestimonialResponse {
    pub id: Uuid,
    pub quote: String,
    pub author_name: String,
    pub author_role: Option<String>,
    pub business_name: Option<String>,
    pub avatar_url: Option<String>,
    pub rating: i16,
}

impl From<Testimonial> for TestimonialResponse {
    fn from(t: Testimonial) -> Self {
        Self {
            id: t.id,
            quote: t.quote,
            author_name: t.author_name,
            author_role: t.author_role,
            business_name: t.business_name,
            avatar_url: t.avatar_url,
            rating: t.rating.unwrap_or(5),
        }
    }
}

/// Request DTO for creating a testimonial (admin only)
#[derive(Debug, Deserialize)]
pub struct CreateTestimonialRequest {
    pub quote: String,
    pub author_name: String,
    pub author_role: Option<String>,
    pub business_name: Option<String>,
    pub avatar_url: Option<String>,
    pub rating: Option<i16>,
    pub display_order: Option<i32>,
}

/// Request DTO for updating a testimonial (admin only)
#[derive(Debug, Deserialize)]
pub struct UpdateTestimonialRequest {
    pub quote: Option<String>,
    pub author_name: Option<String>,
    pub author_role: Option<String>,
    pub business_name: Option<String>,
    pub avatar_url: Option<String>,
    pub rating: Option<i16>,
    pub display_order: Option<i32>,
    pub is_active: Option<bool>,
}
