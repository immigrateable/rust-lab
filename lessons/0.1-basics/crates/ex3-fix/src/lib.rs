//! 0.1-ex3 · Fix the bugs
//!
//! This file doesn't compile. Fix it one error at a time, using the compiler's messages.
//! Don't change the function signatures.

/// Total length in milliseconds of `count` clips that are `each_ms` long.
pub fn total_ms(count: u32, each_ms: u32) -> u64 {
    let total = count * each_ms;
    total;
}

/// Counts down from `start` to 0 and returns how many steps that took.
pub fn countdown(start: u32) -> u32 {
    let steps = 0;
    let mut n = start;
    while n > 0 {
        n -= 1;
        steps += 1;
    }
    steps
}
