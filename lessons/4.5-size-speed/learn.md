# 4.5 Size and speed

**TL;DR:** In the browser, wasm size is download time and allocation is per-frame cost. Shrink the file with release settings and `wasm-opt`. Make hot code fast by not doing work: borrow instead of copying, count instead of collecting, reuse buffers, binary-search sorted data, and keep big data on the Rust side so only small results cross to JS. Measure: this course counts allocations in tests.

## The idea

| JavaScript habit | Rust/wasm version |
| --- | --- |
| Bundle size via tree-shaking and minifying | `opt-level = "z"`, `lto`, `panic = "abort"`, `wasm-opt -Oz` |
| `str.toLowerCase() === 'song'` | `s.eq_ignore_ascii_case("song")`: no new string |
| `arr.filter(f).length` | `iter.filter(f).count()`: no new Vec |
| building strings with `+` in a loop | one `String::with_capacity`, or a reused `&mut String` with `clear()` |
| `cues.find(c => ...)` every frame | `partition_point` on sorted cues |
| sending arrays to JS each frame | keep them in a `#[wasm_bindgen]` struct, return one string |

Size settings (workspace root Cargo.toml):

```toml
[profile.release]
opt-level = "z"     # optimize for size
lto = true          # whole-program optimization across crates
codegen-units = 1   # slower build, smaller output
panic = "abort"     # no unwinding code
strip = true
```

`wasm-pack build --release` runs `wasm-opt` too. Check the result with `ls -l pkg/*.wasm`; a subtitle library like subcore lands around 100 KB before compression.

## Worked example

```rust
pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// O(log n), no allocation: cues must be sorted by start.
pub fn at(cues: &[Cue], ms: u32) -> Option<&Cue> {
    let i = cues.partition_point(|c| c.start_ms <= ms);
    i.checked_sub(1).map(|i| &cues[i]).filter(|c| ms < c.end_ms)
}

/// Writes into the caller's buffer: after the first frame, no allocation at all.
pub fn render_into(out: &mut String, cues: &[Cue], ms: u32) {
    out.clear();
    if let Some(c) = at(cues, ms) {
        out.push_str(&c.text);
    }
}

/// Counting without collecting.
pub fn songs(kinds: &[&str]) -> usize {
    kinds.iter().filter(|k| k.eq_ignore_ascii_case("song")).count()
}
```

In tests, `testkit::count_allocs(|| render_into(&mut buf, &cues, 1_500))` gives the result and the number of heap allocations, so "no allocation per frame" becomes something the check can see.

<!-- second-example -->
Allocation-free trimming and one-allocation joins:

```rust
/// Trims every caption in place. No new Strings.
pub fn trim_all(texts: &mut [String]) {
    for s in texts {
        let end = s.trim_end().len();
        s.truncate(end);
        let start = s.len() - s.trim_start().len();
        s.drain(..start);
    }
}

/// Joins with " / ": exactly one allocation, sized up front.
pub fn join(texts: &[&str]) -> String {
    let len = texts.iter().map(|t| t.len()).sum::<usize>() + 3 * texts.len().saturating_sub(1);
    let mut out = String::with_capacity(len);
    for (i, t) in texts.iter().enumerate() {
        if i > 0 {
            out.push_str(" / ");
        }
        out.push_str(t);
    }
    out
}
```
