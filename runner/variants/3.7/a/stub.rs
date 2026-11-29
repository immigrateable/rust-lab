//! Prove 3.7 (variant a)

/// "-500" gives Some(-500) and `debug!(value, "parsed offset")`. Anything else gives None and
/// `warn!(input = %s, "bad offset")`.
pub fn parse_offset(s: &str) -> Option<i64> {
    todo!("{s}")
}
