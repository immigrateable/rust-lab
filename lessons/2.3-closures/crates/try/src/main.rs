// Try 2.3: run it (`course try`), read the error, guess the fix.

fn shifter(ms: u64) -> impl Fn(u64) -> u64 {
    |t| t + ms
}

fn main() {
    let later = shifter(1_500);
    println!("{}", later(2_000));
}
