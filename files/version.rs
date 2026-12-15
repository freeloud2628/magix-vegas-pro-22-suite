//! Static build info for Magix Vegas Pro 22 Suite.

pub const BUILD_VERSION: &str  = "v4.3.1";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "0badb566639d";
pub const BUILD_TIMESTAMP: u64 = 1787793450;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Magix Vegas Pro 22 Suite", BUILD_VERSION, BUILD_CHANNEL)
}
