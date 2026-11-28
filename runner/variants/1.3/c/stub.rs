//! Prove 1.3 (variant c)

#[derive(Debug, PartialEq)]
pub enum Command {
    Seek { to_s: u32 },
    Speed { percent: u8 },
    Mute,
}

/// "seek 90" → Seek { to_s: 90 }; "speed 150" → Speed { percent: 150 } (only 50..=200);
/// "mute" → Mute. Surrounding spaces are ignored. Anything else → None.
pub fn parse_command(s: &str) -> Option<Command> {
    todo!("{s}")
}
