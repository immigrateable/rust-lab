//! Prove 2.5 (variant e)
//!
//! No `String`, `to_owned`, `to_string`, `format!` or `Box::leak`.

#[derive(Clone, Copy)]
pub enum Kind {
    Dialogue,
    Song,
    Sound,
}

/// "Dialogue", "Song" or "[sound]".
pub fn label(kind: Kind) -> &str {
    match kind {
        Kind::Dialogue => "Dialogue",
        Kind::Song => "Song",
        Kind::Sound => "[sound]",
    }
}

/// The cue's own name, or the kind's label when the name is missing or empty.
pub fn name_or_label(name: Option<&str>, kind: Kind) -> &str {
    todo!("{name:?} {}", label(kind))
}

/// The label of each kind, in order.
pub fn labels(kinds: &[Kind]) -> Vec<&str> {
    todo!("{}", kinds.len())
}
