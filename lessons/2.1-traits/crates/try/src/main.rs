// Try 2.1: run it (`course try`), read the error, guess the fix.

struct Cue {
    start_ms: u64,
    text: String,
}

fn main() {
    let cue = Cue {
        start_ms: 1500,
        text: "Hola".into(),
    };
    println!("{cue}");
}
