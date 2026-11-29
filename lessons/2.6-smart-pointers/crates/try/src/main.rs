// Try 2.6: run it (`course try`), read the error, guess the fix.

// A timeline is either the end, or a cue followed by the rest of the timeline.
enum Timeline {
    End,
    Cue(String, Timeline),
}

fn count(t: &Timeline) -> usize {
    match t {
        Timeline::End => 0,
        Timeline::Cue(_, rest) => 1 + count(rest),
    }
}

fn main() {
    let t = Timeline::Cue("Hello".to_string(), Timeline::End);
    println!("{} cues", count(&t));
}
