//! Prove 5.4 (variant a)

use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// The dot-separated parts after `-`, empty for a release.
    pub pre: Vec<String>,
}

impl Version {
    /// "1.2.0" or "1.2.0-beta.2"; None for anything else (pre-release parts non-empty).
    pub fn parse(s: &str) -> Option<Version> {
        todo!("{s}")
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// major, minor, patch first. Then a release beats any pre-release; pre-releases compare part
/// by part: numeric parts as numbers (and below text parts), text parts as text; more parts
/// wins when all shared parts are equal.
impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        todo!("{:?} {:?}", self.pre, other.pre)
    }
}
