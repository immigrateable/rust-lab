//! Prove 2.4 (variant b)
//!
//! Frame n starts at n * 1000 / fps ms (integer division). Frames that would start at
//! or after `duration_ms` are not part of the clip.

pub struct Frames {
    fps: u64,
    duration_ms: u64,
    next: u64,
}

impl Frames {
    pub fn new(fps: u64, duration_ms: u64) -> Self {
        assert!(fps > 0, "fps must be above 0");
        Frames {
            fps,
            duration_ms,
            next: 0,
        }
    }
}

// Write `impl Iterator for Frames` here: items are (frame number, start ms).

/// The number of the frame on screen at `ms`: the last frame starting at or before it.
/// None when `ms` is outside the clip.
pub fn frame_at(fps: u64, duration_ms: u64, ms: u64) -> Option<u64> {
    todo!("{fps} {duration_ms} {ms}")
}
