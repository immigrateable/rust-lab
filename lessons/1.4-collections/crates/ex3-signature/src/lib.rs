//! 1.4-ex3 · Write from signature

use std::collections::BTreeMap;

/// Groups `(speaker, text)` lines by speaker. Each speaker's texts stay in their
/// original order; speakers come out sorted by name. Nothing is copied.
pub fn group_by_speaker<'a>(lines: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, Vec<&'a str>> {
    todo!("{} lines", lines.len())
}
