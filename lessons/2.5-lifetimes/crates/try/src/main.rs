// Try 2.5: run it (`course try`), read the error, guess the fix.

fn longer(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let first = String::from("Hello there");
    let second = String::from("Hi");
    println!("{}", longer(&first, &second));
}
