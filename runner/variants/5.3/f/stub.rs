//! Prove 5.3 (variant f)

/// Expands `$APPDATA` and `$HOME` at the start of each pattern with the given folders, then
/// matches part by part (split on '/'): `*` matches exactly one part (any text, or a part
/// glob like `*.srt`), `**` matches zero or more parts, anything else must be equal. A path
/// containing a `..` part never matches.
pub fn allowed(patterns: &[&str], appdata: &str, home: &str, path: &str) -> bool {
    todo!("{patterns:?} {appdata} {home} {path}")
}
