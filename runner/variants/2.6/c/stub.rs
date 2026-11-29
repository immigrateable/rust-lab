//! Prove 2.6 (variant c)

use std::rc::Rc;

pub struct Line {
    pub speaker: Rc<str>,
    pub text: String,
}

/// `lines` are (index into `speakers`, text). Each speaker's name is allocated once and
/// shared by all of their lines.
pub fn assign(speakers: &[&str], lines: &[(usize, &str)]) -> Vec<Line> {
    todo!("{speakers:?} {}", lines.len())
}
