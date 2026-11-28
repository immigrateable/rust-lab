//! 1.3-ex2 · Fill the gap

/// A parsed "MM:SS" timestamp, or why it was rejected.
#[derive(Debug, PartialEq)]
pub enum Stamp {
    Seconds(u32),
    Invalid(&'static str),
}

/// Parses "MM:SS" into total seconds.
/// Rejects: no ':' ("missing ':'"), non-numbers ("not a number"), SS of 60 or more
/// ("seconds must be below 60").
pub fn parse_mm_ss(s: &str) -> Stamp {
    let Some((mm, ss)) = s.split_once(':') else {
        return Stamp::Invalid("missing ':'");
    };
    let (Ok(m), Ok(sec)) = (mm.parse::<u32>(), ss.parse::<u32>()) else {
        todo!("leave with the Invalid value for non-numbers")
    };
    if todo!("the condition for out-of-range seconds ({m}:{sec})") {
        return Stamp::Invalid("seconds must be below 60");
    }
    Stamp::Seconds(m * 60 + sec)
}
