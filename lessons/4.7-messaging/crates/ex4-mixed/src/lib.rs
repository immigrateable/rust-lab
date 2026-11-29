//! 4.7-ex4 · Mixed: the protocol in Rust

/// The worker's state.
pub struct State {
    /// Added to the video time before looking up cues.
    pub offset_ms: i32,
    /// (start, end, text).
    pub cues: Vec<(u32, u32, String)>,
}

/// Messages and replies (JSON):
/// - `{"type":"textAt","ms":N}` gives `{"text":"..."}` or `{"text":null}` for the cue at
///   `N - offset_ms` (stopping at 0)
/// - `{"type":"setOffset","ms":N}` sets offset_ms, gives `{"ok":true}`
/// - `{"type":"getState"}` gives `{"offsetMs":N,"cues":<count>}`
/// - anything else gives `{"error":"<serde's message>"}`
pub fn handle(json: &str, state: &mut State) -> String {
    todo!("{json} {}", state.cues.len())
}
