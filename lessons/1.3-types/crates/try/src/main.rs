// Try 1.3: run it (`course try`), read the error, guess the fix.

enum Mode {
    Ahead,
    Live,
    Off,
}

fn label(m: Mode) -> &'static str {
    match m {
        Mode::Ahead => "ahead",
        Mode::Live => "live",
    }
}

fn main() {
    println!("{}", label(Mode::Off));
}
