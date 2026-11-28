//! Prove 2.3 (variant d)
//!
//! Give `Rules` a field that can hold different closures, then write `add` and
//! `check`. A rule returns `Some(message)` when it finds a problem, else None.

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Default)]
pub struct Rules {}

impl Rules {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, rule: impl Fn(&Cue) -> Option<String> + 'static) {
        todo!()
    }

    /// Messages from every rule that found a problem, in the order the rules were added.
    pub fn check(&self, cue: &Cue) -> Vec<String> {
        todo!("{}", cue.text)
    }
}
