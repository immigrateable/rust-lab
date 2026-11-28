//! 2.3-ex2 · Fill the gap

/// Text steps run in order; each gets the previous step's output.
/// One boxed text step. A `type` alias keeps the field readable.
type Step = Box<dyn Fn(&str) -> String>;

#[derive(Default)]
pub struct Pipeline {
    steps: Vec<Step>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a step at the end. Returns the pipeline, so calls chain.
    pub fn step(mut self, step: impl Fn(&str) -> String + 'static) -> Self {
        todo!("store the step after {} others", self.steps.len())
    }

    /// Runs every step in order. With no steps, the text comes back unchanged.
    pub fn run(&self, text: &str) -> String {
        todo!("run {} steps on {text}", self.steps.len())
    }
}

/// A step that puts `tag` in front of the text.
/// This one doesn't compile yet (E0373): fixing that is part of the gap.
pub fn prefix(tag: String) -> impl Fn(&str) -> String {
    |s| todo!("put {tag} in front of {s}")
}
