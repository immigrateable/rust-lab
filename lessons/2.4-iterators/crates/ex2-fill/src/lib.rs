//! 2.4-ex2 · Fill the gap: your own iterator
//!
//! This doesn't compile until you fill in `type Item`.

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
}

/// Timestamps from a start up to (not including) an end, `step_ms` apart.
pub struct Ticks {
    next_ms: u64,
    end_ms: u64,
    step_ms: u64,
}

/// `ticks(0, 1000, 250)` yields 0, 250, 500, 750.
pub fn ticks(start_ms: u64, end_ms: u64, step_ms: u64) -> Ticks {
    assert!(step_ms > 0, "step_ms must be above 0");
    Ticks {
        next_ms: start_ms,
        end_ms,
        step_ms,
    }
}

impl Iterator for Ticks {
    type Item = ___;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("{} {} {}", self.next_ms, self.end_ms, self.step_ms)
    }
}

/// How many ticks from 0 to the latest cue end, `step_ms` apart, land inside a cue
/// (`start_ms <= t < end_ms`).
pub fn covered(cues: &[Cue], step_ms: u64) -> usize {
    todo!("{} cues every {step_ms} ms", cues.len())
}
