// Try 1.6: run it (`course try`), read the error, guess the fix.

mod audio {
    fn gain() -> f32 {
        0.5
    }
}

fn main() {
    println!("gain {}", audio::gain());
}
