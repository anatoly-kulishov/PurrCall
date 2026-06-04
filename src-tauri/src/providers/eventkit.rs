//! macOS EventKit bridge (v1.1).
//! MVP uses Google/Microsoft OAuth; on Mac, users can also add accounts via
//! System Settings → Internet Accounts and rely on demo/OAuth paths.

#[cfg(target_os = "macos")]
pub fn eventkit_available() -> bool {
    true
}

#[cfg(not(target_os = "macos"))]
pub fn eventkit_available() -> bool {
    false
}
