//! Prove 2.5 (variant c)

pub struct Cue {
    pub speaker: String,
    pub text: String,
}

/// Walks a slice of cues it doesn't own.
pub struct Cursor<'a> {
    cues: &'a [Cue],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(cues: &'a [Cue]) -> Self {
        Cursor { cues, pos: 0 }
    }

    /// From the current position: the next cue by `who`, and the cursor moves past it.
    /// None when there is none left; the cursor then stays where it was.
    pub fn next_by(&mut self, who: &str) -> Option<&Cue> {
        todo!("{} {} {who}", self.cues.len(), self.pos)
    }
}
