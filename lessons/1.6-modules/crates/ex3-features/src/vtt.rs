//! WebVTT output (optional).

/// First line of every WebVTT file.
///
/// ```
/// assert_eq!(mod_features::vtt::header(), "WEBVTT");
/// ```
pub fn header() -> &'static str {
    "WEBVTT"
}
