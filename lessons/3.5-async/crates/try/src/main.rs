// Try 3.5: run it (`course try`), read the error, guess the fix.

async fn cue_count(name: &str) -> usize {
    name.len()
}

fn main() {
    let n = cue_count("film.srt");
    println!("{}", n + 1);
}
