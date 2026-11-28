//! 1.1-ex2 · Fix the bug: used after move
//!
//! `report` doesn't compile: `names` moves into `count_long`, then gets used again.
//! Fix it by borrowing. Copying (`.clone()` and friends) is banned here.

/// How many names are longer than 3 bytes.
pub fn count_long(names: Vec<String>) -> usize {
    let mut n = 0;
    for name in names {
        if name.len() > 3 {
            n += 1;
        }
    }
    n
}

/// (how many names are long, all names joined with ", ")
pub fn report(names: Vec<String>) -> (usize, String) {
    let long = count_long(names);
    let joined = names.join(", ");
    (long, joined)
}
