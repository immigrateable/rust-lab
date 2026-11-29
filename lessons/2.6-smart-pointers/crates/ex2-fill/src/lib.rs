//! 2.6-ex2 · Fill the gap: shared cues
//!
//! This doesn't compile until you fill in both `___`.

use std::rc::Rc;

pub struct Cue {
    pub text: String,
}

/// A track holds cues that other tracks may hold too. Nobody copies a Cue.
#[derive(Default)]
pub struct Track {
    pub cues: Vec<___>,
}

impl Track {
    /// Adds `cue`, shared with whoever else holds it.
    pub fn add(&mut self, cue: &Rc<Cue>) {
        self.cues.push(___);
    }

    /// The texts, in order.
    pub fn texts(&self) -> Vec<&str> {
        todo!()
    }
}

/// How many owners `cue` has right now.
pub fn owners(cue: &Rc<Cue>) -> usize {
    todo!("{}", cue.text)
}

/// A new track with the cues of `track` whose text contains `word`: shared, not copied.
pub fn filtered(track: &Track, word: &str) -> Track {
    todo!("{} {word}", track.cues.len())
}
