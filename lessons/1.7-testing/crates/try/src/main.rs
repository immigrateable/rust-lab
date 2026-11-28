// Try 1.7: run it (`course try`), read the failure, guess the bug.

fn clamp_volume(v: i32) -> u8 {
    if v > 100 { 100 } else { v as u8 }
}

fn main() {
    assert_eq!(clamp_volume(-5), 0, "a negative volume should clamp to 0");
    println!("ok");
}
