//! Prove 3.7 (variant b)

pub struct Cue {
    pub text: String,
}

/// The texts joined by "\n". Span: `render{name=.. count=..}`; event: info "rendered".
pub fn render(name: &str, cues: &[Cue]) -> String {
    todo!("{name} {}", cues.len())
}
