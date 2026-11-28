//! Prove 2.1 (variant a)
//!
//! Implement `std::fmt::Display`:
//! - `Span { start_ms: 1500, end_ms: 2000 }` prints "1.500s-2.000s"
//! - `Clip { name: "intro", span }` prints "intro (1.500s-2.000s)", using Span's Display

pub struct Span {
    pub start_ms: u64,
    pub end_ms: u64,
}

pub struct Clip {
    pub name: String,
    pub span: Span,
}
