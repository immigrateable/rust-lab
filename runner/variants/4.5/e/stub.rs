//! Prove 4.5 (variant e)

pub struct Renderer {
    buf: String,
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer { buf: String::new() }
    }

    /// `cues` are (start, end, text); the texts showing at `ms`, joined by " | ".
    pub fn render(&mut self, cues: &[(u32, u32, &str)], ms: u32) -> &str {
        todo!("{} {} {ms}", self.buf, cues.len())
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Renderer::new()
    }
}
