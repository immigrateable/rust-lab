//! Prove 3.3 (variant a)

use std::io::{self, BufRead};

/// The last `n` lines, oldest first. Fewer when the input is shorter.
pub fn last_lines<R: BufRead>(reader: R, n: usize) -> io::Result<Vec<String>> {
    let _ = reader;
    todo!("{n}")
}
