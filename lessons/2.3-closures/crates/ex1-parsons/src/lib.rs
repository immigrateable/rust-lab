//! 2.3-ex1 · Parsons problem
//!
//! Put these lines inside `count_if` in the right order, then give `F` the bound
//! that allows calling `pred(x)`: `where F: ___`.
//!
//! ```text
//!     n
//!             n += 1;
//!     for x in items {
//!     let mut n = 0;
//!         }
//!         if pred(x) {
//!     }
//! ```

/// How many items `pred` says yes to.
pub fn count_if<T, F>(items: &[T], pred: F) -> usize {
    todo!("arrange the lines above for {} items", items.len())
}
