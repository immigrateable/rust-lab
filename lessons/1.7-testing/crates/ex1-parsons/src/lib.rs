//! 1.7-ex1 · Parsons problem
//!
//! The function below is correct. Put these lines at the bottom of this file, in the
//! right order, and fill the blank (`___`). `course check` then plants bugs in
//! `clamp_volume` and counts how many your test catches.
//!
//! ```text
//!         assert_eq!(clamp_volume(0), 0);
//!     #[test]
//! mod tests {
//!         assert_eq!(clamp_volume(___), 100);
//!     }
//!         assert_eq!(clamp_volume(42), 42);
//!     use super::*;
//! #[cfg(test)]
//!         assert_eq!(clamp_volume(-5), 0);
//!         assert_eq!(clamp_volume(100), 100);
//!     fn clamps_at_both_ends() {
//! }
//! ```

/// Clamps a requested volume into 0..=100.
pub fn clamp_volume(v: i32) -> u8 {
    if v < 0 {
        0
    } else if v > 100 {
        100
    } else {
        v as u8
    }
}
