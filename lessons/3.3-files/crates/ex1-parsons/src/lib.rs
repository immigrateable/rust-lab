//! 3.3-ex1 · Parsons problem
//!
//! Put these lines inside `count_text_lines` in the right order.
//!
//! ```text
//!         if !line.trim().is_empty() {
//!     Ok(n)
//!     let mut n = 0;
//!         let line = line?;
//!     }
//!     for line in reader.lines() {
//!             n += 1;
//!         }
//! ```

use std::io::{self, BufRead};

/// How many lines contain something other than whitespace.
pub fn count_text_lines<R: BufRead>(reader: R) -> io::Result<usize> {
    let _ = reader;
    todo!("arrange the lines above")
}
