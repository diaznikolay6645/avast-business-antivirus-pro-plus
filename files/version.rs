//! Static build info for Avast Business Antivirus Pro Plus.

pub const BUILD_VERSION: &str  = "v3.5.17";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5eeb4d4dbe5d";
pub const BUILD_TIMESTAMP: u64 = 1735627641;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Avast Business Antivirus Pro Plus", BUILD_VERSION, BUILD_CHANNEL)
}
