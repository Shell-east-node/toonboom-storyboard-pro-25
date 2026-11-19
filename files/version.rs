//! Static build info for Toonboom Storyboard Pro 25.

pub const BUILD_VERSION: &str  = "v3.8.6";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "9a1242023e4b";
pub const BUILD_TIMESTAMP: u64 = 1798284528;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Toonboom Storyboard Pro 25", BUILD_VERSION, BUILD_CHANNEL)
}
