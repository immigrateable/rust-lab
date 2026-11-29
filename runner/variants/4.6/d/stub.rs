//! Prove 4.6 (variant d)

/// Pattern `<scheme>://<host><path>`: scheme is `http`, `https` or `*` (either of those two);
/// host is exact, `*` (any) or `*.domain` (domain itself or any subdomain); path is a glob where
/// `*` matches any run of characters. Host comparison ignores case. Bad patterns match nothing.
pub fn matches(pattern: &str, url: &str) -> bool {
    todo!("{pattern} {url}")
}
