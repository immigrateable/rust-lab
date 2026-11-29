// Try 3.1: run it (`course try`), read the error, guess the fix.

#[cfg(feature = "json")]
fn to_json(text: &str) -> String {
    format!("{{\"text\":{text:?}}}")
}

fn main() {
    println!("{}", to_json("Hello"));
}
