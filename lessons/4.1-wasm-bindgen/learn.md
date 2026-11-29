# 4.1 WebAssembly with wasm-bindgen

**TL;DR:** WebAssembly (wasm) is a compact binary format browsers run next to JavaScript at near-native speed. Rust compiles to it with the `wasm32-unknown-unknown` target. `wasm-bindgen` writes the glue: mark functions and structs with `#[wasm_bindgen]` and they become a JS module you `import`. Keep the exported surface small and made of simple types; keep the logic in plain Rust you can test natively.

## The idea

| JavaScript | Rust → wasm |
| --- | --- |
| `export function shift(text, by)` | `#[wasm_bindgen] pub fn shift(text: &str, by: i32) -> String` |
| `export class Timer { constructor(o) {} }` | `#[wasm_bindgen] pub struct Timer` + `#[wasm_bindgen(constructor)]` |
| `throw new Error(msg)` | return `Err(String)` from an exported fn |
| npm package | `wasm-pack build --target web` gives `pkg/` with `.wasm` + `.js` |
| `import { shift } from './lib.js'` | `import init, { shift } from './pkg/rustdub.js'; await init();` |

Setup, once: `rustup target add wasm32-unknown-unknown` (and `cargo install wasm-pack` to package for the web). Cargo.toml:

```toml
[lib]
crate-type = ["cdylib", "rlib"]   # .wasm for the browser, rlib for tests and other crates

[dependencies]
wasm-bindgen = "=0.2.130"
```

## Worked example

```rust
use wasm_bindgen::prelude::*;

/// JS: shiftText("1000|Hi\n2000|Bye", -500)
#[wasm_bindgen(js_name = shiftText)]
pub fn shift_text(text: &str, by: i32) -> String {
    text.lines()
        .filter_map(|l| l.split_once('|'))
        .map(|(ms, t)| {
            let ms: i64 = ms.parse().unwrap_or(0);
            format!("{}|{t}\n", (ms + i64::from(by)).max(0))
        })
        .collect()
}

/// JS: const timer = new Timer(250); timer.apply(1000); timer.offset
#[wasm_bindgen]
pub struct Timer {
    offset_ms: i32,
}

#[wasm_bindgen]
impl Timer {
    #[wasm_bindgen(constructor)]
    pub fn new(offset_ms: i32) -> Timer {
        Timer { offset_ms }
    }

    pub fn apply(&self, ms: u32) -> u32 {
        (i64::from(ms) + i64::from(self.offset_ms)).clamp(0, i64::from(u32::MAX)) as u32
    }

    #[wasm_bindgen(getter)]
    pub fn offset(&self) -> i32 {
        self.offset_ms
    }
}
```

```js
// In the page, after `wasm-pack build --target web`:
import init, { shiftText, Timer } from './pkg/rustdub.js';
await init();                     // fetches and starts the .wasm
console.log(shiftText('1000|Hi', -500));
const t = new Timer(250);
console.log(t.apply(1000), t.offset);
```

Natively, `shift_text` and `Timer` are plain Rust: test them with `cargo test`. The course check also builds the library for wasm32, which catches exports that can't cross the boundary.

<!-- second-example -->
Fallible constructors, enums and errors:

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Srt,
    Vtt,
}

#[wasm_bindgen]
pub fn detect(text: &str) -> Format {
    if text.starts_with("WEBVTT") { Format::Vtt } else { Format::Srt }
}

#[wasm_bindgen]
pub struct Track {
    lines: Vec<String>,
}

#[wasm_bindgen]
impl Track {
    /// JS: `new Track(text)` throws when the text is empty.
    #[wasm_bindgen(constructor)]
    pub fn new(text: &str) -> Result<Track, String> {
        if text.trim().is_empty() {
            return Err("empty track".to_string());
        }
        Ok(Track { lines: text.lines().map(String::from).collect() })
    }

    /// Owned String out: JS can't hold a borrow into Rust memory.
    pub fn line(&self, i: usize) -> Option<String> {
        self.lines.get(i).cloned()
    }

    #[wasm_bindgen(js_name = fromLines)]
    pub fn from_lines(lines: Vec<String>) -> Track {
        Track { lines }
    }
}
```

A Rust panic in wasm becomes `RuntimeError: unreachable` in the browser console. The `console_error_panic_hook` crate logs the real message; better still, return `Result` for anything that can go wrong.
