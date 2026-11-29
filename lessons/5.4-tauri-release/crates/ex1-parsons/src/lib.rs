//! 5.4-ex1 · Parsons problem
//!
//! Put these lines inside `parse` in the right order.
//!
//! ```text
//!     it.next().is_none().then_some(t)
//!     let mut it = v.split('.').map(|p| p.parse::<u64>().ok());
//!     let t = (it.next()??, it.next()??, it.next()??);
//! ```

/// "1.10.2" as (1, 10, 2); None unless exactly three dot-separated whole numbers.
pub fn parse(v: &str) -> Option<(u64, u64, u64)> {
    todo!("arrange the lines above: {v}")
}
