//! Prove 1.3 (variant e)

/// Where a subtitle sits on the video. `x` and `y` are percentages, 0..=100.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Position {
    Top,
    Bottom,
    At { x: u8, y: u8 },
}

/// Mirrors the position vertically: Top <-> Bottom, `At { x, y }` -> `At { x, y: 100 - y }`.
pub fn flip(p: Position) -> Position {
    todo!("{p:?}")
}

/// CSS for the position: "top: 0", "bottom: 0" or "left: {x}%; top: {y}%".
pub fn css(p: Position) -> String {
    todo!("{p:?}")
}
