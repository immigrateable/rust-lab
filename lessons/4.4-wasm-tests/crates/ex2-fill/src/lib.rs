//! 4.4-ex2 · Fill the gap: one test, two targets
//!
//! This doesn't compile until you fill in both `___`.

/// Clamps a shift so no cue starts before 0: the offset, raised to at least `-first_start`.
pub fn safe_offset(first_start: u32, offset: i32) -> i32 {
    offset.max(-(first_start.min(i32::MAX as u32) as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg_attr(___)]
    #[cfg_attr(___)]
    fn keeps_cues_at_or_after_zero() {
        assert_eq!(safe_offset(1_000, -500), -500);
        assert_eq!(safe_offset(1_000, -5_000), -1_000);
        assert_eq!(safe_offset(0, 250), 250);
        assert_eq!(safe_offset(u32::MAX, i32::MIN), -i32::MAX);
    }
}
