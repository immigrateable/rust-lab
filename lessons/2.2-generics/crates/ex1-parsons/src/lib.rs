//! 2.2-ex1 · Parsons problem
//!
//! Put these lines inside `largest` in the right order, then give `T` the bound
//! that allows `>`: `largest<T: ___>`.
//!
//! ```text
//!     Some(best)
//!     let mut best = xs.first()?;
//!         }
//!     for x in xs {
//!             best = x;
//!     }
//!         if x > best {
//! ```

/// The biggest item (the first one wins ties), or None when `xs` is empty.
pub fn largest<T>(xs: &[T]) -> Option<&T> {
    todo!("arrange the lines above for {} items", xs.len())
}
