# 4.4 Testing with wasm-bindgen-test

**TL;DR:** Code that touches `JsValue`, `js-sys` or `web-sys` must be tested inside a JS engine: mark those tests `#[wasm_bindgen_test]` and run `cargo test --target wasm32-unknown-unknown`, which uses `wasm-bindgen-test-runner` (Node by default). Pure Rust is best tested on both targets with one test and two `cfg_attr`s, so you keep fast native runs and mutation testing. Compare JS objects by their JSON, never with `==`.

## The idea

| JavaScript (Jest/Vitest) | Rust for wasm |
| --- | --- |
| `test('x', () => ...)` | `#[wasm_bindgen_test] fn x() { ... }` |
| `npm test` (Node) | `cargo test --target wasm32-unknown-unknown` (Node via the runner) |
| `--environment jsdom` | `wasm_bindgen_test_configure!(run_in_browser)` + a WebDriver |
| `expect(a).toEqual(b)` deep compare | compare `JSON.stringify` strings; JsValue `==` is `===` |
| mutation testing (Stryker) | `cargo mutants` (native code only) |

Cargo.toml: `[dev-dependencies] wasm-bindgen-test = "0.3"`. The runner comes from `cargo install wasm-bindgen-cli` (same version as `wasm-bindgen`), and the course's `.cargo/config.toml` points cargo at it.

## Worked example

```rust
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// Pure: tested on both targets.
pub fn srt_time(ms: u32) -> String {
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1_000 % 60, ms % 1_000)
}

#[derive(Serialize)]
struct Cue<'a> {
    start: String,
    text: &'a str,
}

/// JS-facing: tested in wasm only.
#[wasm_bindgen]
pub fn cue_object(ms: u32, text: &str) -> Result<JsValue, JsError> {
    Ok(serde_wasm_bindgen::to_value(&Cue { start: srt_time(ms), text })?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    fn formats_times() {
        assert_eq!(srt_time(0), "00:00:00,000");
        assert_eq!(srt_time(3_725_004), "01:02:05,004");
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test::wasm_bindgen_test]
    fn builds_objects() {
        let v = cue_object(1_000, "Hi").unwrap();
        let json: String = js_sys::JSON::stringify(&v).unwrap().into();
        assert_eq!(json, r#"{"start":"00:00:01,000","text":"Hi"}"#);
    }
}
```

`cargo test` runs `formats_times`; `cargo test --target wasm32-unknown-unknown` runs both.

<!-- second-example -->
Are the tests good enough? Mutation testing changes your code on purpose (`<` to `<=`, `+` to `-`, a body to `Default::default()`) and reruns the tests. Each change the tests don't notice is a "survivor":

```text
$ cargo mutants
src/lib.rs:12: replace < with <= in overlaps ... NOT CAUGHT
src/lib.rs:20: replace clamp_offset -> i32 with 0 ... caught
8 mutants tested: 1 missed, 7 caught
```

Each survivor points at a missing test: here, two cues that touch exactly (`end == start`). The course's check runs cargo-mutants on your native tests and asks for a minimum score.
