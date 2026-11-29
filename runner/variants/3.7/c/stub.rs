//! Prove 3.7 (variant c)

/// gap = next_start - prev_end, in ms.
/// gap < 0: `error!(overlap_ms = -gap, "overlap")`
/// gap > 5000: `warn!(gap_ms = gap, "long gap")`
/// otherwise: `trace!(gap_ms = gap, "gap ok")`
pub fn check_gap(prev_end: i64, next_start: i64) -> i64 {
    todo!("{prev_end} {next_start}")
}
