//! Prove 5.4 (variant f)

#[derive(Clone, Copy)]
pub enum Channel {
    Stable,
    Beta,
}

/// `available` holds versions like "1.2.0" and "1.3.0-beta.1" (a pre-release has a "-").
/// Compare by major.minor.patch, and a release beats a pre-release of the same numbers.
/// Returns the best version for the channel that is newer than `installed` (which may itself
/// be a pre-release), or None. Unparsable entries are skipped.
pub fn channel_update<'a>(
    available: &[&'a str],
    installed: &str,
    channel: Channel,
) -> Option<&'a str> {
    let _ = channel;
    todo!("{available:?} {installed}")
}
