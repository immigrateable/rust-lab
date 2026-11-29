//! 5.4-ex4 · Mixed: decide an update

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    pub platforms: HashMap<String, Platform>,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct Platform {
    pub signature: String,
    pub url: String,
}

#[derive(Debug, PartialEq)]
pub enum Decision {
    /// Newer, with a signed download for this platform.
    Update {
        version: String,
        url: String,
        notes: String,
    },
    /// Not newer than what's installed.
    UpToDate,
    /// Newer, but nothing usable for this platform (missing, unsigned, or not https).
    NotForThisPlatform,
}

#[derive(Debug, PartialEq)]
pub enum CheckError {
    /// The manifest isn't JSON of the right shape.
    BadManifest(String),
    /// A version that isn't major.minor.patch (the bad text).
    BadVersion(String),
}

/// What to do, given the manifest JSON, the installed version and this platform's key.
pub fn check(json: &str, installed: &str, platform: &str) -> Result<Decision, CheckError> {
    todo!("{json} {installed} {platform}")
}
