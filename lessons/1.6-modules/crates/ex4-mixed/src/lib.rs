//! 1.6-ex4

pub enum Line {
    Dialogue { speaker: String, text: String },
    Sound(String),
    Blank,
}

/// Dialogue: "SPEAKER: text", or just "text" when the speaker is empty.
/// Sound: "[door slams]". Blank: "".
pub fn render(line: &Line) -> String {
    match line {
        Line::Dialogue { speaker, text } => format!("{speaker}: {text}"),
        Line::Dialogue { speaker, text } if speaker.is_empty() => text.clone(),
        Line::Blank => String::new(),
    }
}
