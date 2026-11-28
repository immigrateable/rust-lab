//! 0.1-ex2 · Fill the gap
//!
//! Replace each `todo!()` with the missing piece. Everything else is done.

/// Describes a subtitle delay for the UI:
/// below 0 is "early", 0 is "on time", 1 to 500 is "slightly late", above 500 is "late".
pub fn describe_delay(ms: i64) -> &'static str {
    if ms < 0 {
        "early"
    } else if ms == 0 {
        todo!("the text for zero")
    } else if todo!("a condition for 1 to 500") {
        "slightly late"
    } else {
        "late"
    }
}
