//! 5.4-ex3 · Fix the bug
//!
//! Two bugs: updates not offered, then Macs never find their download.

/// The platform key for an OS and CPU as Rust names them (std::env::consts::OS and ARCH):
/// "macos" is "darwin" in updater manifests, other names stay as they are.
pub fn platform_key(os: &str, arch: &str) -> String {
    let os = match os {
        "win" => "windows",
        other => other,
    };
    format!("{os}-{arch}")
}

/// True when `available` is a newer version than `installed` (both "major.minor.patch").
pub fn is_newer(available: &str, installed: &str) -> bool {
    available > installed
}
