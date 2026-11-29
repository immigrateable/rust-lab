//! Prove 3.2 (variant b)

// subtool convert <INPUT> --to <FORMAT>     (FORMAT is any text)
// subtool shift <INPUT> --by <MS>            (MS may be negative)
// subtool info <INPUT>... [--json]           (one or more inputs)

#[derive(Debug, PartialEq)]
pub enum Cmd {
    Convert { input: String, to: String },
    Shift { input: String, by: i64 },
    Info { inputs: Vec<String>, json: bool },
}

pub fn parse(args: &[&str]) -> Result<Cmd, clap::Error> {
    todo!("{args:?}")
}
