# 1.6 Modules, crates and Cargo

**TL;DR:** modules organise code and **hide** it: everything is private until you write `pub`. A crate's public API is exactly what you marked public. Cargo features switch optional code on and off at compile time.

## The idea

JS exports what you `export`; Rust is the same idea, enforced by the compiler.

```text
src/lib.rs            mod timing;        // private module, file src/timing.rs
                      pub mod format;    // public module, file src/format.rs
                      pub use timing::shift;  // re-export: users write mycrate::shift
src/timing.rs         pub fn shift(...)        // pub inside a private module
                      pub(crate) fn helper()   // whole crate may call it, other crates can't
src/format.rs         pub fn srt_time(...)
```

| Marker | Visible to |
| --- | --- |
| (nothing) | this module and its children |
| `pub(super)` | the parent module too |
| `pub(crate)` | the whole crate |
| `pub` | everyone who can reach the module |

Words: a **crate** is one library or binary; a **package** is a `Cargo.toml` (one or more crates); a **workspace** builds several packages together (this course is one).

**Features** compile optional parts:

```toml
[features]
default = []        # nothing extra unless asked
vtt = []            # `cargo test --features vtt`
```

```rust
#[cfg(feature = "vtt")]
pub mod vtt;        // only compiled when the feature is on
```

**Doc comments**: `///` documents the next item and `//!` the module. Code blocks in them are compiled and run by `cargo test`, so examples never rot.

## Worked example

```rust
// src/lib.rs
//! Subtitle toolkit.

mod timing;                 // private: internal layout can change freely
pub mod format;
pub use timing::shift;      // the one timing function we promise to keep

// src/timing.rs
/// Shifts a time by `delta` ms, never below zero.
///
/// ```
/// assert_eq!(subkit::shift(500, -800), 0);
/// ```
pub fn shift(ms: u64, delta: i64) -> u64 {
    ms.saturating_add_signed(delta)
}
```

Users can call `subkit::shift` and `subkit::format::…`; `subkit::timing` doesn't exist for them.

<!-- second-example -->
```rust
// ✗ helper must be shared between modules, so someone made it pub
pub mod parse { pub fn clean(s: &str) -> &str { s.trim() } }
// → now `mycrate::parse::clean` is public API forever

// ✓ share inside the crate only
pub mod parse { pub(crate) fn clean(s: &str) -> &str { s.trim() } }
// other modules call crate::parse::clean; other crates get E0624
```

Same code, one word changed. `pub(crate)` shares without promising.
