//! Prove 1.3 (variant f)

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// "#rrggbb" (hex, any case, surrounding spaces ignored) -> Color. Anything else -> None.
pub fn parse_color(s: &str) -> Option<Color> {
    todo!("{s}")
}
