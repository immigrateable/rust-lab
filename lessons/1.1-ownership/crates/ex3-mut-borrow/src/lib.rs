//! 1.1-ex3 · Fix the bug: borrowing to change things
//!
//! Neither function compiles. Fix both without copying data.

/// Adds `suffix` to the end of every line, in place.
pub fn add_suffix(lines: &mut [String], suffix: &str) {
    for line in lines.iter() {
        line.push_str(suffix);
    }
}

/// Logs the current last line, adds `line`, and returns the new length.
pub fn push_and_count(list: &mut Vec<String>, line: String) -> usize {
    let previous = list.last();
    list.push(line);
    if let Some(p) = previous {
        println!("previous last line: {p}");
    }
    list.len()
}
