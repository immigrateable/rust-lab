// Try 2.7: run it (`course try`), read the error, guess the fix.

struct Cue {
    start_ms: u64,
    text: String,
}

fn main() {
    let cue = Cue {
        start_ms: 1_000,
        text: "Hello".to_string(),
    };
    let json = serde_json::to_string(&cue).unwrap();
    println!("{json}");
}
