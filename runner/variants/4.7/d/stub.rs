//! Prove 4.7 (variant d)

pub struct Throttle<T> {
    interval_ms: u64,
    last_ms: Option<u64>,
    pending: Option<T>,
}

impl<T> Throttle<T> {
    pub fn new(interval_ms: u64) -> Self {
        Throttle {
            interval_ms,
            last_ms: None,
            pending: None,
        }
    }

    /// A value arrives at `now_ms`. Returns Some(value) to save now (the first value, or one
    /// at least `interval_ms` after the last save); otherwise keeps it as pending (replacing
    /// any older pending value) and returns None. A save clears pending.
    pub fn offer(&mut self, now_ms: u64, value: T) -> Option<T> {
        let _ = (
            now_ms,
            value,
            self.interval_ms,
            &self.last_ms,
            &self.pending,
        );
        todo!()
    }

    /// The pending value, if any, to save at shutdown or after a timer.
    pub fn flush(&mut self) -> Option<T> {
        todo!()
    }
}
