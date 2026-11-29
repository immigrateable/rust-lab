//! Prove 3.7 (variant f)

use std::collections::HashMap;
use tracing::Level;

/// Runs `f` with a subscriber made of `tracing_subscriber::registry()` plus your
/// `LevelCounter` layer, and returns how many events `f` emitted at each level.
pub fn count_levels(f: impl FnOnce()) -> HashMap<Level, usize> {
    let _ = f;
    todo!()
}
