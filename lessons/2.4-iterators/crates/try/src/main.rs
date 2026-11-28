// Try 2.4: run it (`course try`), read the error, guess the fix.

struct Cue {
    start_ms: u64,
}

fn main() {
    let cues = vec![Cue { start_ms: 0 }, Cue { start_ms: 1_500 }];
    let starts: Vec<u64> = cues.iter().map(|c| c.start_ms);
    println!("{starts:?}");
}
