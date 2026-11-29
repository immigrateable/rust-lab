//! Prove 3.4 (variant d)

use std::sync::atomic::AtomicUsize;

/// The sum of `items`, computed on up to 4 threads. `progress` goes up by 1 per item handled.
pub fn sum_with_progress(items: &[u32], progress: &AtomicUsize) -> u64 {
    let _ = progress;
    todo!("{}", items.len())
}
