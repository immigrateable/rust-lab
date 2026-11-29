//! 3.1-ex4 · Mixed: exporters behind features

pub struct Cue {
    pub ms: u64,
    pub text: String,
}

pub trait Export {
    /// "text", "srt" or "json".
    fn name(&self) -> &'static str;
    fn export(&self, cues: &[Cue]) -> String;
}

// Write `Text` (every build), `Srt` (feature `srt`) and `Json` (feature `json`), each
// implementing Export:
//   text: "{ms} {text}\n" per cue
//   srt:  "{n}: {text}\n" per cue, n from 1
//   json: [{"ms":1,"text":"a"},...] with the text written by {:?}

/// Every exporter in this build, in the order text, srt, json.
pub fn exporters() -> Vec<Box<dyn Export>> {
    todo!()
}

/// The exporter called `name`, if this build has it.
pub fn exporter(name: &str) -> Option<Box<dyn Export>> {
    todo!("{name}")
}
