//! Prove 1.3 (variant b)

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Captions {
    Hidden,
    Shown { size: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    Toggle,
    Bigger,
    Smaller,
}

/// Toggle: Hidden becomes Shown at size 2; Shown becomes Hidden.
/// Bigger / Smaller: change size by 1 while Shown, staying within 1..=4; ignored while Hidden.
/// No `_ =>` catch-all arm.
pub fn press(c: Captions, k: Key) -> Captions {
    todo!("{c:?} {k:?}")
}
