//! Prove 5.3 (variant b)

#[derive(Debug, PartialEq)]
pub enum Kind {
    /// `<plugin>:default`
    Default,
    /// `<plugin>:allow-<command>`
    Allow(String),
    /// `<plugin>:deny-<command>`
    Deny(String),
    /// any other set name, e.g. `fs:read-all`
    Set(String),
}

#[derive(Debug, PartialEq)]
pub struct Permission {
    pub plugin: String,
    pub kind: Kind,
}

impl Permission {
    /// Plugin and name are non-empty, made of lowercase ASCII letters, digits and `-`, and
    /// separated by exactly one `:`. Err("bad permission") otherwise. `allow-`/`deny-` need a
    /// command after them.
    pub fn parse(s: &str) -> Result<Permission, &'static str> {
        todo!("{s}")
    }
}
