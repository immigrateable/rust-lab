//! 2.2-ex2 · Fill the gap

use std::fmt::Display;

/// Items on a timeline, kept sorted by start time (ms). An item shows from its start
/// until the next item starts.
pub struct Timeline<T> {
    items: Vec<(u64, T)>,
}

impl<T> Default for Timeline<T> {
    fn default() -> Self {
        Timeline { items: Vec::new() }
    }
}

impl<T> Timeline<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an item, keeping start order (equal starts: the newer one goes after).
    pub fn add(&mut self, start_ms: u64, item: T) {
        let i = self.items.partition_point(|(s, _)| *s <= start_ms);
        self.items.insert(i, (start_ms, item));
    }

    /// The item showing at `ms`: the last one that started at or before it.
    pub fn at(&self, ms: u64) -> Option<&T> {
        todo!("find the item showing at {ms}")
    }
}

impl<T: Display> Timeline<T> {
    /// One "start: item" line per item, in order.
    pub fn render(&self) -> String {
        todo!("{} lines", self.items.len())
    }
}
