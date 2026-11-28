// Try 1.4: run it (`course try`), read the error, guess the fix.
use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    counts.insert("bea", 3);
    let ana = counts["ana"];
    println!("ana spoke {ana} lines");
}
