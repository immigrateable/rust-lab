//! 4.5-ex1 · Parsons problem
//!
//! Put these lines inside `render_into` in the right order.
//!
//! ```text
//!         out.push_str(&c.text);
//!     out.clear();
//!             out.push('\n');
//!     for c in cues.iter().filter(|c| c.start_ms <= ms && ms < c.end_ms) {
//!         if !out.is_empty() {
//!     }
//!         }
//! ```

pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// The texts showing at `ms`, joined by "\n", written into `out` (its old content is gone).
pub fn render_into(out: &mut String, cues: &[Cue], ms: u32) {
    let _ = (out, cues, ms);
    todo!("arrange the lines above")
}
