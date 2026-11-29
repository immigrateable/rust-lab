//! Prove 3.1 (variant f)

#[derive(Clone, Copy)]
pub enum Color {
    /// Code 31.
    Red,
    /// Code 32.
    Green,
}

/// `"\x1b[31m" + text + "\x1b[0m"` for Red (32 for Green); the text unchanged with `plain`.
pub fn paint(text: &str, color: Color) -> String {
    let _ = color;
    todo!("{text}")
}
