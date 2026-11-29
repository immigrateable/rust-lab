//! subcore: read, write, convert and shift SRT and VTT subtitles.
//!
//! The rules are in the project brief on the page.

use thiserror::Error;

/// One subtitle cue. In JSON its keys are camelCase: `{"startMs":1000,"endMs":2500,"text":"Hi"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum Error {
    /// `line` is 1-based.
    #[error("line {line}: {msg}")]
    Parse { line: usize, msg: String },
    #[error("unknown format `{0}`")]
    UnknownFormat(String),
    #[error("bad JSON: {0}")]
    Json(String),
}

/// A subtitle file format.
pub trait Format {
    /// "srt" or "vtt".
    fn name(&self) -> &'static str;
    fn parse(&self, input: &str) -> Result<Vec<Cue>, Error>;
    fn write(&self, cues: &[Cue]) -> String;
}

pub struct Srt;
pub struct Vtt;

impl Format for Srt {
    fn name(&self) -> &'static str {
        "srt"
    }

    fn parse(&self, input: &str) -> Result<Vec<Cue>, Error> {
        todo!("{input}")
    }

    fn write(&self, cues: &[Cue]) -> String {
        todo!("{cues:?}")
    }
}

impl Format for Vtt {
    fn name(&self) -> &'static str {
        "vtt"
    }

    fn parse(&self, input: &str) -> Result<Vec<Cue>, Error> {
        todo!("{input}")
    }

    fn write(&self, cues: &[Cue]) -> String {
        todo!("{cues:?}")
    }
}

/// The format called `name` ("srt" or "vtt", any case).
pub fn format_for(name: &str) -> Result<Box<dyn Format>, Error> {
    todo!("{name}")
}

/// VTT when `input` starts with "WEBVTT" (after an optional BOM), SRT otherwise.
pub fn detect(input: &str) -> Box<dyn Format> {
    todo!("{input}")
}

/// Parses `input` in its detected format and writes it in the format called `to`.
pub fn convert(input: &str, to: &str) -> Result<String, Error> {
    todo!("{input} {to}")
}

/// Moves every cue by `offset_ms`. Times stop at 0.
pub fn shift(cues: &mut [Cue], offset_ms: i64) {
    todo!("{cues:?} {offset_ms}")
}

/// The cue showing at `ms` (`start_ms <= ms < end_ms`), if any.
pub fn at(cues: &[Cue], ms: u64) -> Option<&Cue> {
    todo!("{cues:?} {ms}")
}

/// The cues as a JSON array with camelCase keys.
pub fn to_json(cues: &[Cue]) -> String {
    todo!("{cues:?}")
}

/// Cues from a JSON array with camelCase keys. Errors become `Error::Json`.
pub fn from_json(json: &str) -> Result<Vec<Cue>, Error> {
    todo!("{json}")
}
