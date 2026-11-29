//! Prove 3.4 (variant a)

/// `items.iter().map(f)` in order, computed on up to `threads` threads (0 counts as 1).
pub fn par_map(items: &[String], f: fn(&str) -> String, threads: usize) -> Vec<String> {
    let _ = f;
    todo!("{} {threads}", items.len())
}
