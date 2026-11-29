//! 3.3-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then a failure with a new file.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Appends `line` and a newline to the log at `path`, creating the file if needed.
pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    let mut f = OpenOptions::new().append(true).open(path)?;
    writeln!(f, "{line}")
}

/// The log's lines; an empty list when the file doesn't exist yet. Other errors come back.
pub fn read_log(path: &Path) -> io::Result<Vec<String>> {
    let text = fs::read_to_string(path);
    Ok(text.lines().map(String::from).collect())
}
