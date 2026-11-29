//! 2.5-ex4 · Mixed (lifetimes + 1.5 errors)
//!
//! SRT text is blocks separated by blank lines. Each block is an index line, a timing
//! line containing ` --> `, and one or more text lines. Lines are trimmed.
//!
//! - `parse_blocks`: every block in order, or the first problem as
//!   `"block N: bad index"`, `"block N: bad timing"` or `"block N: no text"` (N counts
//!   from 1).
//! - `longest_line`: the longest text line across all blocks (the first one on a tie).
//! - `Block` copies its text today. Make it borrow from the source instead.

pub struct Block {
    pub index: u32,
    pub timing: String,
    pub lines: Vec<String>,
}

pub fn parse_blocks(src: &str) -> Result<Vec<Block>, String> {
    todo!("{}", src.len())
}

pub fn longest_line(blocks: &[Block]) -> Option<&str> {
    todo!("{}", blocks.len())
}
