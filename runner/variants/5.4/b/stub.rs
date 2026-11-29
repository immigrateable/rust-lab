//! Prove 5.4 (variant b)

/// At least two dot-separated parts; each part is ASCII letters, digits or `-`, starts with a
/// letter, and isn't empty. The whole id is at most 255 characters and doesn't end in `.app`.
/// Err with the first rule broken, in this order: "too long", "needs at least two parts",
/// "empty part", "bad character", "part must start with a letter", "must not end in .app".
pub fn check_identifier(id: &str) -> Result<(), &'static str> {
    todo!("{id}")
}
