// Try 5.4: run it (`course try`), read the message, guess the fix.

fn newer(available: &str, installed: &str) -> bool {
    available > installed
}

fn main() {
    let (available, installed) = ("1.10.0", "1.9.3");
    assert!(
        newer(available, installed),
        "{available} is newer than {installed}, but the check says no"
    );
}
