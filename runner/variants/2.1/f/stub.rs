//! Prove 2.1 (variant f)
//!
//! Implement `PartialEq for Line` by hand (deriving compares every field byte for byte):
//! lines are equal when `text` matches after trimming and lowercasing. `speaker` is ignored.

#[derive(Debug)]
pub struct Line {
    pub speaker: String,
    pub text: String,
}
