# 1.5 Errors: Option, Result and ?

**TL;DR:** `Option` = maybe missing, `Result` = may fail with a reason. Return them instead of crashing. `?` passes errors up. Libraries define typed errors with `thiserror`; apps add context with `anyhow`. No `unwrap` in library code.

## The idea

JS throws and hopes someone catches. Rust puts failure in the return type, so callers can't forget it:

| You have | Want | Write |
| --- | --- | --- |
| `Result<T, E>` | the value or return the error | `let v = r?;` |
| `Option<T>` | the value or return None | `let v = o?;` |
| `Option<T>` | a `Result` | `o.ok_or(MyError::Missing)?` |
| `Result<T, E1>` | error type `E2` | `r.map_err(E2::from)?` or `#[from]` |
| anything | a default | `.unwrap_or(0)` / `.unwrap_or_default()` |

`.unwrap()` and `.expect()` crash on failure. Fine in tests and quick scripts, banned in library code here.

## Worked example

```rust
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CueError {
    #[error("line {line}: missing \"-->\"")]
    MissingArrow { line: usize },
    #[error("bad number: {0}")]
    Number(#[from] ParseIntError),      // lets `?` convert ParseIntError
}

/// "1000 --> 2500" on line `line` → (1000, 2500).
pub fn parse_timing(text: &str, line: usize) -> Result<(u64, u64), CueError> {
    let (a, b) = text
        .split_once("-->")
        .ok_or(CueError::MissingArrow { line })?;  // Option → Result → ?
    let start = a.trim().parse()?;                  // ParseIntError → CueError
    let end = b.trim().parse()?;
    Ok((start, end))
}
```

In an application, wrap errors with context instead of defining types:

```rust
fn main() -> anyhow::Result<()> {
    use anyhow::Context;
    let text = std::fs::read_to_string("cues.srt").context("reading cues.srt")?;
    let (s, e) = parse_timing(&text, 1).context("first cue")?;
    println!("{s}..{e}");
    Ok(())
}
// error shown as:  first cue: line 1: missing "-->"
```

<!-- second-example -->
```rust
// ✗ crashes the whole program on "12a"
fn volume(s: &str) -> u8 {
    s.parse().unwrap()
}

// ✓ hands the problem to the caller
fn volume(s: &str) -> Result<u8, std::num::ParseIntError> {
    s.parse()            // already a Result: just return it
}

// caller decides:
let v = volume(input).unwrap_or(50);   // default
let v = volume(input)?;                // or pass it further up
```

One signature change moves the decision to the caller, where the context lives.
