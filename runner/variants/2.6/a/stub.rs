//! Prove 2.6 (variant a)

/// A chain of lines, ending in `End`.
#[derive(Debug, PartialEq)]
pub enum Script {
    End,
    Line(String, Box<Script>),
}

impl Script {
    /// The chain with these lines, first line first.
    pub fn from_lines(lines: &[&str]) -> Script {
        todo!("{lines:?}")
    }

    /// How many lines.
    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// The texts, first line first.
    pub fn texts(&self) -> Vec<&str> {
        todo!()
    }
}
