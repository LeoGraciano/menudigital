//! Unit Security Settings Model
//!
//! Per-unit security configuration for:
//! - Network validation (allowed IPs)
//! - Geolocation validation
//! - Rate limiting
//! - Token durations

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Security settings for a unit
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct UnitSecuritySettings {
    pub unit_id: Uuid,

    // Network validation
    /// List of allowed IP ranges (CIDR notation)
    pub allowed_ip_ranges: Option<Vec<String>>,
    /// If true, block orders from IPs outside allowed ranges
    pub require_local_network: bool,

    // Geolocation validation
    /// Establishment latitude
    pub location_lat: Option<rust_decimal::Decimal>,
    /// Establishment longitude
    pub location_long: Option<rust_decimal::Decimal>,
    /// Allowed radius in meters
    pub location_radius_meters: i32,
    /// If true, require customer to be within radius
    pub require_geolocation: bool,

    // Rate limiting
    /// Maximum orders per customer session
    pub max_orders_per_session: i32,
    /// Maximum items per order
    pub max_items_per_order: i32,
    /// Minimum seconds between orders
    pub min_seconds_between_orders: i32,

    // Token configuration
    /// Customer token duration in hours
    pub customer_token_duration_hours: i32,
    /// Staff access token duration in minutes
    pub staff_access_token_minutes: i32,
    /// Staff refresh token duration in hours
    pub staff_refresh_token_hours: i32,

    // Additional security
    /// Require device fingerprint
    pub require_device_fingerprint: bool,
    /// Block concurrent sessions from same device
    pub block_concurrent_sessions: bool,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for UnitSecuritySettings {
    fn default() -> Self {
        Self {
            unit_id: Uuid::nil(),
            allowed_ip_ranges: None,
            require_local_network: false,
            location_lat: None,
            location_long: None,
            location_radius_meters: 100,
            require_geolocation: false,
            max_orders_per_session: 20,
            max_items_per_order: 50,
            min_seconds_between_orders: 30,
            customer_token_duration_hours: 4,
            staff_access_token_minutes: 15,
            staff_refresh_token_hours: 8,
            require_device_fingerprint: false,
            block_concurrent_sessions: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

impl UnitSecuritySettings {
    /// Check if an IP is allowed
    pub fn is_ip_allowed(&self, ip: &str) -> bool {
        if !self.require_local_network {
            return true;
        }

        match &self.allowed_ip_ranges {
            Some(ranges) if !ranges.is_empty() => {
                ranges.iter().any(|range| match_cidr(ip, range))
            }
            _ => true, // No ranges configured = allow all
        }
    }

    /// Check if location is within allowed radius
    pub fn is_location_allowed(&self, lat: f64, long: f64) -> bool {
        if !self.require_geolocation {
            return true;
        }

        match (self.location_lat, self.location_long) {
            (Some(unit_lat), Some(unit_long)) => {
                let distance = haversine_distance(
                    lat, long,
                    unit_lat.to_string().parse().unwrap_or(0.0),
                    unit_long.to_string().parse().unwrap_or(0.0),
                );
                distance <= self.location_radius_meters as f64
            }
            _ => true, // No location configured = allow all
        }
    }

    /// Get customer token duration as chrono Duration
    pub fn customer_token_duration(&self) -> chrono::Duration {
        chrono::Duration::hours(self.customer_token_duration_hours as i64)
    }

    /// Get staff access token duration as chrono Duration
    pub fn staff_access_token_duration(&self) -> chrono::Duration {
        chrono::Duration::minutes(self.staff_access_token_minutes as i64)
    }

    /// Get staff refresh token duration as chrono Duration
    pub fn staff_refresh_token_duration(&self) -> chrono::Duration {
        chrono::Duration::hours(self.staff_refresh_token_hours as i64)
    }
}

/// Check if an IP address matches a CIDR range
///
/// # Examples
/// ```
/// assert!(match_cidr("192.168.1.100", "192.168.1.0/24"));
/// assert!(!match_cidr("10.0.0.1", "192.168.1.0/24"));
/// ```
fn match_cidr(ip: &str, cidr: &str) -> bool {
    // Parse CIDR notation (e.g., "192.168.1.0/24")
    let parts: Vec<&str> = cidr.split('/').collect();
    if parts.len() != 2 {
        // Invalid CIDR format, fallback to exact match
        return ip == cidr;
    }

    let network_ip = parts[0];
    let prefix_len: u8 = match parts[1].parse() {
        Ok(n) if n <= 32 => n,
        _ => return ip == network_ip, // Invalid prefix length
    };

    // Parse IP addresses to u32
    let ip_u32 = match ip_to_u32(ip) {
        Some(ip) => ip,
        None => return false,
    };

    let network_u32 = match ip_to_u32(network_ip) {
        Some(ip) => ip,
        None => return false,
    };

    // Calculate network mask
    let mask = if prefix_len == 0 {
        0u32
    } else {
        !0u32 << (32 - prefix_len)
    };

    // Check if IP is in the network
    (ip_u32 & mask) == (network_u32 & mask)
}

/// Convert IPv4 address string to u32
fn ip_to_u32(ip: &str) -> Option<u32> {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 {
        return None;
    }

    let mut result = 0u32;
    for (i, part) in parts.iter().enumerate() {
        let octet: u8 = part.parse().ok()?;
        result |= (octet as u32) << (24 - (i * 8));
    }
    Some(result)
}

/// Calculate distance between two points using Haversine formula
fn haversine_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();
    let delta_lat = (lat2 - lat1).to_radians();
    let delta_lon = (lon2 - lon1).to_radians();

    let a = (delta_lat / 2.0).sin().powi(2)
        + lat1_rad.cos() * lat2_rad.cos() * (delta_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().asin();

    EARTH_RADIUS_METERS * c
}

/// Request to update security settings
#[derive(Debug, Deserialize)]
pub struct UpdateSecuritySettingsRequest {
    pub allowed_ip_ranges: Option<Vec<String>>,
    pub require_local_network: Option<bool>,
    pub location_lat: Option<f64>,
    pub location_long: Option<f64>,
    pub location_radius_meters: Option<i32>,
    pub require_geolocation: Option<bool>,
    pub max_orders_per_session: Option<i32>,
    pub max_items_per_order: Option<i32>,
    pub min_seconds_between_orders: Option<i32>,
    pub customer_token_duration_hours: Option<i32>,
    pub require_device_fingerprint: Option<bool>,
    pub block_concurrent_sessions: Option<bool>,
}

/// Response for security settings
#[derive(Debug, Serialize)]
pub struct SecuritySettingsResponse {
    pub unit_id: Uuid,
    pub require_local_network: bool,
    pub require_geolocation: bool,
    pub location_radius_meters: i32,
    pub max_orders_per_session: i32,
    pub max_items_per_order: i32,
    pub min_seconds_between_orders: i32,
    pub customer_token_duration_hours: i32,
    pub require_device_fingerprint: bool,
    pub block_concurrent_sessions: bool,
}

impl UnitSecuritySettings {
    pub fn to_response(self) -> SecuritySettingsResponse {
        SecuritySettingsResponse {
            unit_id: self.unit_id,
            require_local_network: self.require_local_network,
            require_geolocation: self.require_geolocation,
            location_radius_meters: self.location_radius_meters,
            max_orders_per_session: self.max_orders_per_session,
            max_items_per_order: self.max_items_per_order,
            min_seconds_between_orders: self.min_seconds_between_orders,
            customer_token_duration_hours: self.customer_token_duration_hours,
            require_device_fingerprint: self.require_device_fingerprint,
            block_concurrent_sessions: self.block_concurrent_sessions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_cidr() {
        // Test /24 subnet
        assert!(match_cidr("192.168.1.100", "192.168.1.0/24"));
        assert!(match_cidr("192.168.1.1", "192.168.1.0/24"));
        assert!(match_cidr("192.168.1.255", "192.168.1.0/24"));
        assert!(!match_cidr("192.168.2.1", "192.168.1.0/24"));
        assert!(!match_cidr("10.0.0.1", "192.168.1.0/24"));

        // Test /16 subnet
        assert!(match_cidr("192.168.1.100", "192.168.0.0/16"));
        assert!(match_cidr("192.168.255.255", "192.168.0.0/16"));
        assert!(!match_cidr("192.169.1.1", "192.168.0.0/16"));

        // Test /32 (single IP)
        assert!(match_cidr("192.168.1.1", "192.168.1.1/32"));
        assert!(!match_cidr("192.168.1.2", "192.168.1.1/32"));

        // Test /0 (all IPs)
        assert!(match_cidr("192.168.1.1", "0.0.0.0/0"));
        assert!(match_cidr("10.0.0.1", "0.0.0.0/0"));

        // Test invalid formats
        assert!(!match_cidr("192.168.1.1", "invalid"));
        assert!(!match_cidr("invalid", "192.168.1.0/24"));
    }

    #[test]
    fn test_ip_to_u32() {
        assert_eq!(ip_to_u32("192.168.1.1"), Some(0xC0A80101));
        assert_eq!(ip_to_u32("0.0.0.0"), Some(0));
        assert_eq!(ip_to_u32("255.255.255.255"), Some(0xFFFFFFFF));
        assert_eq!(ip_to_u32("invalid"), None);
        assert_eq!(ip_to_u32("192.168.1"), None);
    }

    #[test]
    fn test_is_ip_allowed() {
        let mut settings = UnitSecuritySettings::default();
        settings.require_local_network = true;
        settings.allowed_ip_ranges = Some(vec!["192.168.1.0/24".to_string()]);

        assert!(settings.is_ip_allowed("192.168.1.100"));
        assert!(!settings.is_ip_allowed("192.168.2.1"));

        // When require_local_network is false, all IPs are allowed
        settings.require_local_network = false;
        assert!(settings.is_ip_allowed("10.0.0.1"));
    }

    #[test]
    fn test_haversine_distance() {
        // São Paulo to Rio de Janeiro ~360km
        let sp_lat = -23.5505;
        let sp_lon = -46.6333;
        let rj_lat = -22.9068;
        let rj_lon = -43.1729;

        let distance = haversine_distance(sp_lat, sp_lon, rj_lat, rj_lon);

        // Should be approximately 360km (360,000 meters)
        assert!(distance > 350_000.0 && distance < 370_000.0);
    }

    #[test]
    fn test_haversine_same_point() {
        let distance = haversine_distance(-23.5505, -46.6333, -23.5505, -46.6333);
        assert!(distance < 1.0); // Less than 1 meter
    }

    #[test]
    fn test_is_location_allowed() {
        let mut settings = UnitSecuritySettings::default();
        settings.require_geolocation = true;
        settings.location_lat = Some(rust_decimal::Decimal::new(-235505, 4)); // -23.5505
        settings.location_long = Some(rust_decimal::Decimal::new(-466333, 4)); // -46.6333
        settings.location_radius_meters = 100;

        // Same location should be allowed
        assert!(settings.is_location_allowed(-23.5505, -46.6333));

        // 1km away should not be allowed (radius is 100m)
        assert!(!settings.is_location_allowed(-23.5605, -46.6333));
    }

    #[test]
    fn test_is_location_allowed_disabled() {
        let settings = UnitSecuritySettings::default();
        // require_geolocation is false by default

        // Any location should be allowed when geolocation is not required
        assert!(settings.is_location_allowed(-22.9068, -43.1729));
    }
}
