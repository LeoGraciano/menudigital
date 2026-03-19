//! Invite Service
//!
//! Handles user invitations and invite acceptance (registration).

use rand::Rng;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::user::{User, UserRole};
use crate::server::models::user_invite::{AcceptInviteRequest, CreateInviteRequest, UserInvite};
use crate::server::repositories::{
    user_invite_repository, user_persona_repository, user_repository,
};
use crate::server::services::auth_service;
use crate::server::services::validate_unit_belongs_to_tenant;

/// Generate a secure random token
fn generate_token() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 32] = rng.random();
    hex::encode(bytes)
}

/// Validate email format
fn is_valid_email(email: &str) -> bool {
    // Basic email validation: must have @ with something before and after
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return false;
    }
    let (local, domain) = (parts[0], parts[1]);

    // Local part must not be empty
    if local.is_empty() {
        return false;
    }

    // Domain must have at least one dot and not be empty parts
    let domain_parts: Vec<&str> = domain.split('.').collect();
    if domain_parts.len() < 2 {
        return false;
    }

    // All domain parts must not be empty
    domain_parts.iter().all(|p| !p.is_empty())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod is_valid_email {
        use super::*;

        #[test]
        fn test_valid_emails() {
            let valid_emails = [
                "user@example.com",
                "test.user@domain.co.uk",
                "name+tag@example.org",
                "user123@test-domain.com",
            ];
            for email in valid_emails {
                assert!(is_valid_email(email), "Email {} should be valid", email);
            }
        }

        #[test]
        fn test_invalid_emails() {
            let invalid_emails = [
                "",
                "no-at-sign",
                "@domain.com",
                "user@",
                "user@domain",
                "user@.com",
                "user@domain.",
                "@domain.com",
            ];
            for email in invalid_emails {
                assert!(!is_valid_email(email), "Email {} should be invalid", email);
            }
        }

        #[test]
        fn test_email_without_domain_dot() {
            assert!(!is_valid_email("user@domain"));
        }

        #[test]
        fn test_email_empty_local() {
            assert!(!is_valid_email("@example.com"));
        }

        #[test]
        fn test_email_empty_domain() {
            assert!(!is_valid_email("user@"));
        }
    }

    mod generate_token {
        use super::*;

        #[test]
        fn test_generate_token_produces_string() {
            let token = generate_token();
            assert!(!token.is_empty());
        }

        #[test]
        fn test_generate_token_produces_hex() {
            let token = generate_token();
            // Should be 64 hex characters (32 bytes)
            assert_eq!(token.len(), 64);
            assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
        }

        #[test]
        fn test_generate_token_produces_unique_tokens() {
            let token1 = generate_token();
            let token2 = generate_token();
            // Should be different (very high probability)
            assert_ne!(token1, token2);
        }
    }
}

/// Create an invite
pub async fn create_invite(
    pool: &PgPool,
    inviter: &User,
    payload: CreateInviteRequest,
) -> AppResult<UserInvite> {
    // Validate email format
    if !is_valid_email(&payload.email) {
        return Err(AppError::Validation("Invalid email format".to_string()));
    }

    // Validate role
    let role = UserRole::from_str(&payload.role)
        .ok_or_else(|| AppError::Validation(format!("Invalid role: {}", payload.role)))?;

    // Check if inviter can invite this role
    let inviter_role = inviter
        .get_role()
        .ok_or_else(|| AppError::Internal("Invalid inviter role".to_string()))?;

    let allowed_roles = inviter_role.can_invite_roles();
    if !allowed_roles.contains(&role) {
        return Err(AppError::Forbidden(format!(
            "You cannot invite users with role: {}",
            payload.role
        )));
    }

    // Determine tenant_id for the invite
    let tenant_id = if role.requires_tenant() {
        // For tenant-level roles, use inviter's tenant
        let tid = inviter.tenant_id.ok_or_else(|| {
            AppError::Validation("Tenant-level invites require a tenant context".to_string())
        })?;

        // CRITICAL: Validate unit belongs to tenant if unit_id is provided
        if let Some(unit_id) = payload.unit_id {
            validate_unit_belongs_to_tenant(pool, unit_id, tid).await?;
        }

        Some(tid)
    } else {
        // Platform-level roles have no tenant
        None
    };

    // Check if there's already a pending invite for this email in this context
    if user_invite_repository::has_pending_invite(pool, &payload.email, tenant_id).await? {
        return Err(AppError::Conflict(
            "There is already a pending invite for this email".to_string(),
        ));
    }

    // Check if user already exists with this email in this context
    let user_exists = if let Some(tid) = tenant_id {
        user_repository::email_exists_in_tenant(pool, &payload.email, tid, None).await?
    } else {
        user_repository::email_exists(pool, &payload.email, None).await?
    };

    if user_exists {
        return Err(AppError::Conflict(
            "A user with this email already exists".to_string(),
        ));
    }

    // Generate token
    let token = generate_token();
    let expires_at = UserInvite::default_expiration();

    // Create invite
    let invite = user_invite_repository::create(
        pool,
        tenant_id,
        &payload.email,
        &payload.role,
        payload.unit_id,
        payload.persona_ids.clone(),
        inviter.id,
        &token,
        expires_at,
    )
    .await?;

    Ok(invite)
}

/// Accept an invite and create a user
pub async fn accept_invite(pool: &PgPool, payload: AcceptInviteRequest) -> AppResult<User> {
    // Find invite by token
    let invite = user_invite_repository::find_by_token(pool, &payload.token)
        .await?
        .ok_or_else(|| AppError::NotFound("Invite not found".to_string()))?;

    // Check if invite is valid
    if !invite.is_valid() {
        if invite.is_accepted() {
            return Err(AppError::Conflict(
                "This invite has already been used".to_string(),
            ));
        }
        if invite.is_expired() {
            return Err(AppError::Gone("This invite has expired".to_string()));
        }
    }

    // Hash password
    let password_hash = auth_service::hash_password(&payload.password)?;

    // Create user
    let user = user_repository::create_from_invite(
        pool,
        invite.tenant_id,
        invite.unit_id,
        &payload.name,
        &invite.email,
        &password_hash,
        payload.phone.as_deref(),
        &invite.role,
        invite.invited_by,
        invite.id,
    )
    .await?;

    // Assign personas if any
    if let Some(persona_ids) = invite.persona_ids
        && !persona_ids.is_empty()
    {
        user_persona_repository::assign_many(pool, user.id, &persona_ids).await?;
    }

    // Mark invite as accepted
    user_invite_repository::mark_accepted(pool, invite.id).await?;

    Ok(user)
}

/// Get invite by ID (for tenant context)
pub async fn get_invite(pool: &PgPool, id: Uuid, tenant_id: Option<Uuid>) -> AppResult<UserInvite> {
    let invite = match tenant_id {
        Some(tid) => user_invite_repository::find_by_id_and_tenant(pool, id, tid).await?,
        None => user_invite_repository::find_by_id(pool, id).await?,
    };

    invite.ok_or_else(|| AppError::NotFound("Invite not found".to_string()))
}

/// Get invite info by token (public - for accept form)
pub async fn get_invite_by_token(pool: &PgPool, token: &str) -> AppResult<UserInvite> {
    let invite = user_invite_repository::find_by_token(pool, token)
        .await?
        .ok_or_else(|| AppError::NotFound("Invite not found".to_string()))?;

    if invite.is_accepted() {
        return Err(AppError::Conflict(
            "This invite has already been used".to_string(),
        ));
    }

    if invite.is_expired() {
        return Err(AppError::Gone("This invite has expired".to_string()));
    }

    Ok(invite)
}

/// List invites for a tenant
pub async fn list_invites(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<UserInvite>> {
    user_invite_repository::find_by_tenant(pool, tenant_id).await
}

/// List pending invites for a tenant
pub async fn list_pending_invites(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<UserInvite>> {
    user_invite_repository::find_pending_by_tenant(pool, tenant_id).await
}

/// List platform invites (platform_admin only)
pub async fn list_platform_invites(pool: &PgPool) -> AppResult<Vec<UserInvite>> {
    user_invite_repository::find_platform_invites(pool).await
}

/// Cancel/delete an invite
pub async fn cancel_invite(pool: &PgPool, id: Uuid, tenant_id: Option<Uuid>) -> AppResult<()> {
    // Verify invite exists and belongs to context
    let invite = get_invite(pool, id, tenant_id).await?;

    if invite.is_accepted() {
        return Err(AppError::Conflict(
            "Cannot cancel an already accepted invite".to_string(),
        ));
    }

    user_invite_repository::delete(pool, id).await
}

/// Resend invite (creates a new token with fresh expiration)
pub async fn resend_invite(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Option<Uuid>,
) -> AppResult<UserInvite> {
    // Get existing invite
    let old_invite = get_invite(pool, id, tenant_id).await?;

    if old_invite.is_accepted() {
        return Err(AppError::Conflict(
            "Cannot resend an already accepted invite".to_string(),
        ));
    }

    // Delete old invite
    user_invite_repository::delete(pool, id).await?;

    // Create new invite with same data but new token
    let token = generate_token();
    let expires_at = UserInvite::default_expiration();

    let new_invite = user_invite_repository::create(
        pool,
        old_invite.tenant_id,
        &old_invite.email,
        &old_invite.role,
        old_invite.unit_id,
        old_invite.persona_ids,
        old_invite.invited_by,
        &token,
        expires_at,
    )
    .await?;

    Ok(new_invite)
}
