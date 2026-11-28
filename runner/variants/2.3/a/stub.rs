//! Prove 2.3 (variant a)
//!
//! - `offset(ms)`: a closure t -> t + ms, clamped at 0 (ms can be negative).
//! - `scale(pct)`: a closure t -> t * pct / 100, rounded down.

pub fn offset(ms: i64) -> impl Fn(u64) -> u64 {
    move |t| todo!("{t} {ms}")
}

pub fn scale(pct: u64) -> impl Fn(u64) -> u64 {
    move |t| todo!("{t} {pct}")
}
