//! 2.6-ex4 · Mixed: a pipeline of filters

use std::cell::RefCell;
use std::rc::Rc;

/// A step that turns a line into a new line, or drops it (None).
pub trait Filter {
    fn apply(&self, text: &str) -> Option<String>;
}

/// Uppercases the line.
pub struct Upper;

/// Drops lines longer than this many characters.
pub struct MaxLen(pub usize);

/// Passes every line on unchanged and records it in a list the caller also holds.
pub struct Recorder {
    pub seen: Rc<RefCell<Vec<String>>>,
}

// Write `impl Filter for Upper`, `for MaxLen` and `for Recorder` here.

#[derive(Default)]
pub struct Pipeline {
    // Store the filters here. Each one has a different type.
}

impl Pipeline {
    /// Adds `f` as the last step.
    pub fn with(self, f: impl Filter + 'static) -> Self {
        let _ = f;
        todo!()
    }

    /// Each line goes through every filter in order; dropped lines are left out.
    pub fn run(&self, lines: &[&str]) -> Vec<String> {
        todo!("{lines:?}")
    }
}
