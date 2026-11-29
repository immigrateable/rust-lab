//! 3.7-ex1 · Parsons problem
//!
//! Put these lines inside `convert` in the right order.
//!
//! ```text
//!     info!(cues, "converted");
//!     if cues == 0 {
//!     cues
//!     let cues = text.lines().filter(|l| l.contains("-->")).count();
//!         warn!("no cues found");
//!     }
//! ```

use tracing::{info, instrument, warn};

/// Counts the timing lines (those containing "-->"), logging what it finds.
#[instrument(skip(text))]
pub fn convert(name: &str, text: &str) -> usize {
    let _ = (info!("x"), warn!("y"));
    todo!("arrange the lines above: {name} {text}")
}
