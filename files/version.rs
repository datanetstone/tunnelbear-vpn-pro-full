//! Static build info for Tunnelbear Vpn Pro Full.

pub const BUILD_VERSION: &str  = "v2.0.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e96e18257e31";
pub const BUILD_TIMESTAMP: u64 = 1738820963;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Tunnelbear Vpn Pro Full", BUILD_VERSION, BUILD_CHANNEL)
}
