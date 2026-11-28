//! Prove 2.3 (variant b)
//!
//! Return a closure that keeps its own counter: the first call gives
//! "{first}. {line}", the next "{first + 1}. {line}", and so on.

pub fn numberer(first: u32) -> impl FnMut(&str) -> String {
    move |line| todo!("{first} {line}")
}
