//! Prove 2.3 (variant e)
//!
//! The returned closure keeps its own cache. Call `f` only for inputs it hasn't
//! seen yet.

pub fn memoize<F: Fn(u64) -> u64>(f: F) -> impl FnMut(u64) -> u64 {
    move |x| todo!("cache {x}")
}
