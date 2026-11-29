# 3.7 Logging with tracing

**TL;DR:** `tracing` separates emitting from output. Your code emits events (`info!`, `warn!`, ...) with structured fields, and spans (`#[instrument]`) that give context to everything inside them. The application installs one subscriber in `main` that decides format, destination and level; libraries never do. Fields beat formatted strings: they stay searchable and machine-readable.

## The idea

| JavaScript | Rust (tracing) |
| --- | --- |
| `console.log(...)` everywhere | `info!(...)`, `debug!(...)`: dropped cheaply when the level is off |
| `` console.warn(`skipped ${i}`) `` | `warn!(index = i, "skipped cue")`: a field, not text |
| winston/pino setup in the app | one subscriber in `main`: `tracing_subscriber::fmt().init()` |
| `logger.child({ file })` | a span: `#[instrument]` or `info_span!("convert", file = %name)` |
| `LOG_LEVEL=debug` | `RUST_LOG=subtool=debug` with an EnvFilter |

Field forms: `cues` (the variable as a field), `name = expr`, `%x` records the Display form, `?x` the Debug form.

## Worked example

```rust
use std::path::Path;
use tracing::{debug, info, instrument, warn};

// A library function: emits, never sets up output.
#[instrument(skip(text), fields(bytes = text.len()))]
pub fn convert(name: &str, text: &str) -> usize {
    let cues = text.lines().filter(|l| l.contains("-->")).count();
    if cues == 0 {
        warn!("no cues found");
    }
    debug!(cues, "counted");
    info!(cues, "converted");
    cues
}

pub fn report(path: &Path, offset: Option<i64>) {
    info!(path = %path.display(), offset = ?offset, "loaded");
}

// The application: one subscriber, at the start of main.
fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();
    convert("a.srt", "1\n00:00:01,000 --> 00:00:02,000\nHi\n");
    report(Path::new("a.srt"), Some(-500));
}
```

Output:

```text
2026-11-29T10:00:00Z DEBUG convert{name="a.srt" bytes=37}: subcore: counted cues=1
2026-11-29T10:00:00Z  INFO convert{name="a.srt" bytes=37}: subcore: converted cues=1
2026-11-29T10:00:00Z  INFO subcore: loaded path=a.srt offset=Some(-500)
```

Every event inside `convert` carries its span, so you can tell which file a line belongs to even when files are processed in parallel.

<!-- second-example -->
Recording later, errors, filters and tests:

```rust
use tracing::{Span, error, field, info, instrument};

#[instrument(fields(result = field::Empty))]
pub fn sum(values: &[u32]) -> u32 {
    let total = values.iter().sum();
    Span::current().record("result", total); // later events show result=...
    info!("done");
    total
}

pub fn load_all(paths: &[&str]) {
    for p in paths {
        if let Err(e) = std::fs::read_to_string(p) {
            error!(path = %p, error = %e, "read failed"); // keep going
        }
    }
}

// main: levels from RUST_LOG (needs the "env-filter" feature of tracing-subscriber).
//   tracing_subscriber::fmt()
//       .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
//       .init();

// Tests: a subscriber just for one closure, writing into a buffer you can read.
//   tracing::subscriber::with_default(subscriber, || sum(&[1, 2]));
```
