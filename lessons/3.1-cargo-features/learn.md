# 3.1 Cargo workspaces and features

**TL;DR:** A workspace keeps several crates in one repo with one `Cargo.lock` and one `target/`: your `subcore` library plus a CLI, an extension and an app that use it by path. Features are named switches in `Cargo.toml` that add code or dependencies at compile time. Code behind `#[cfg(feature = "x")]` only exists when `x` is on. Optional dependencies are built only when a feature turns them on.

## The idea

| JavaScript | Rust |
| --- | --- |
| npm workspaces: `packages/*` with one lockfile | `[workspace] members = ["crates/*"]` with one Cargo.lock |
| `"core": "workspace:*"` | `subcore = { path = "../subcore" }` |
| A build flag read at run time: `if (process.env.JSON)` | A feature read at compile time: `#[cfg(feature = "json")]`, the other code isn't even built |
| `optionalDependencies` | `serde_json = { version = "1", optional = true }` and `json = ["dep:serde_json"]` |
| `index.js` re-exporting modules | `pub use` and a `prelude` module |

Turning features on: `cargo build --features json`, `cargo test --features "json stats"`, or `default = ["json"]` in `[features]`.

## Worked example

`Cargo.toml`:

```toml
[package]
name = "subexport"
version = "0.1.0"
edition = "2024"

[dependencies]
serde_json = { version = "1", optional = true }

[features]
default = []
json = ["dep:serde_json"]
full = ["json"]          # a feature can turn on others
```

`src/lib.rs`:

```rust
pub struct Cue {
    pub ms: u64,
    pub text: String,
}

// In every build.
pub fn to_text(cues: &[Cue]) -> String {
    cues.iter().map(|c| format!("{} {}\n", c.ms, c.text)).collect()
}

// Only with `--features json`. serde_json is only available then too.
#[cfg(feature = "json")]
pub fn to_json(cues: &[Cue]) -> String {
    let items: Vec<serde_json::Value> = cues
        .iter()
        .map(|c| serde_json::json!({ "ms": c.ms, "text": c.text }))
        .collect();
    serde_json::Value::Array(items).to_string()
}

// One name, two versions: exactly one of them is compiled.
#[cfg(feature = "json")]
pub fn default_format() -> &'static str { "json" }
#[cfg(not(feature = "json"))]
pub fn default_format() -> &'static str { "text" }

// cfg! is a bool: both branches must compile in every build.
pub fn features() -> Vec<&'static str> {
    if cfg!(feature = "json") { vec!["json"] } else { vec![] }
}
```

Code that calls a feature-only item must be behind the same feature, or the default build fails with E0425. Tests for feature-only code go in a file that starts with `#![cfg(feature = "json")]`.

<!-- second-example -->
A workspace root and a re-exported API:

```toml
# Cargo.toml at the repo root
[workspace]
resolver = "3"
members = ["crates/subcore", "crates/subtool"]

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
```

```toml
# crates/subtool/Cargo.toml
[dependencies]
subcore = { path = "../subcore" }
serde = { workspace = true }
```

```rust
// crates/subcore/src/lib.rs: the layout stays private, the API stays short.
mod srt;
mod time;

pub use srt::Srt;
pub use time::parse_ms;

pub mod prelude {
    pub use crate::{Srt, parse_ms};
}

// crates/subtool/src/main.rs
use subcore::prelude::*;
```

`cargo test -p subcore` tests one crate, `cargo test --workspace` all of them.
