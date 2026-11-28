//! 2.1-ex2 · Fill the gap

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// "hh:mm:ss.mmm"
pub fn stamp(ms: u64) -> String {
    let s = ms / 1000;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        s / 3600,
        s / 60 % 60,
        s % 60,
        ms % 1000
    )
}

pub trait Format {
    /// One cue in this format.
    fn cue(&self, c: &Cue) -> String;

    /// Text before the first cue. Most formats have none.
    fn header(&self) -> &'static str {
        ""
    }

    /// The whole file: the header, then each cue followed by a blank line ("\n\n").
    fn file(&self, cues: &[Cue]) -> String {
        todo!(
            "header, then cue + \"\\n\\n\" for each of {} cues",
            cues.len()
        )
    }
}

/// Just the text.
pub struct Plain;

impl Format for Plain {
    fn cue(&self, c: &Cue) -> String {
        c.text.clone()
    }
}

/// WebVTT: starts with "WEBVTT\n\n"; each cue is "start --> end\ntext".
pub struct Vtt;

impl Format for Vtt {
    fn cue(&self, c: &Cue) -> String {
        format!("{} --> {}\n{}", stamp(c.start_ms), stamp(c.end_ms), c.text)
    }

    fn header(&self) -> &'static str {
        todo!("the WebVTT header")
    }
}
