//! Static build info for Wondershare Pdfelement Mac Pro.

pub const BUILD_VERSION: &str  = "v1.1.5";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "840bd7c46c86";
pub const BUILD_TIMESTAMP: u64 = 1786837446;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Wondershare Pdfelement Mac Pro", BUILD_VERSION, BUILD_CHANNEL)
}
