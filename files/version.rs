//! Static build info for Image Line Fruity Granulizer.

pub const BUILD_VERSION: &str  = "v3.1.0";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "aa79787128dd";
pub const BUILD_TIMESTAMP: u64 = 1766972697;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Image Line Fruity Granulizer", BUILD_VERSION, BUILD_CHANNEL)
}
