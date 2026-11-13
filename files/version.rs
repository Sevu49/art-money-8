//! Static build info for Art Money 8.

pub const BUILD_VERSION: &str  = "v1.7.15";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "14cfc35e77ff";
pub const BUILD_TIMESTAMP: u64 = 1771644316;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Art Money 8", BUILD_VERSION, BUILD_CHANNEL)
}
