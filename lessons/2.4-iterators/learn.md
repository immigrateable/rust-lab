# 2.4 Iterators

**TL;DR:** Rust's array methods live on iterators. `cues.iter()` gives an iterator; adapters like `map`, `filter`, `zip`, `enumerate` and `flat_map` build up a chain; a consumer like `collect`, `sum`, `count` or `max` runs it. Nothing happens before the consumer: iterators are lazy. Any type becomes an iterator by implementing one method, `next`, and then gets every adapter for free.

## The idea

| JavaScript | Rust |
| --- | --- |
| `cues.map(c => c.ms)` | `cues.iter().map(\|c\| c.ms).collect::<Vec<_>>()` |
| `cues.filter(c => c.ok)` | `cues.iter().filter(\|c\| c.ok)` |
| `cues.reduce((a, c) => a + c.ms, 0)` | `cues.iter().map(\|c\| c.ms).sum::<u64>()` or `.fold(0, \|a, c\| a + c.ms)` |
| `cues.find(...)`, `findIndex`, `some`, `every` | `.find(...)`, `.position(...)`, `.any(...)`, `.all(...)` |
| `cues.flatMap(c => c.words)` | `.flat_map(\|c\| c.text.split_whitespace())` |
| `cues.forEach((c, i) => ...)` | `for (i, c) in cues.iter().enumerate() { ... }` |
| runs right away, builds an array each step | lazy: one pass, no array until `collect` |

Three ways to start: `.iter()` lends `&T` items, `.iter_mut()` lends `&mut T`, `.into_iter()` (what `for x in v` uses) moves the `T`s out and uses up the collection.

## Worked example

```rust
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// Chain: filter, map, consume.
pub fn total_long_ms(cues: &[Cue], min: u64) -> u64 {
    cues.iter()
        .map(|c| c.end_ms - c.start_ms)
        .filter(|&d| d >= min)
        .sum()
}

/// collect decides what it builds from the type you ask for.
let texts: Vec<&str> = cues.iter().map(|c| c.text.as_str()).collect();
let joined: String = texts.join(" / ");

/// enumerate gives (index, item); zip walks two iterators side by side.
for (i, c) in cues.iter().enumerate() {
    println!("{}. {}", i + 1, c.text);
}
let gaps: Vec<u64> = cues
    .iter()
    .zip(cues.iter().skip(1))
    .map(|(a, b)| b.start_ms.saturating_sub(a.end_ms))
    .collect();

/// An iterator of Results collects into a Result: the first Err wins.
let starts: Result<Vec<u64>, _> = "0\n1500".lines().map(|l| l.parse::<u64>()).collect();

/// min_by_key / max_by_key return an Option: the slice may be empty.
let longest = cues.iter().max_by_key(|c| c.end_ms - c.start_ms);
```

Nothing in a chain runs until `sum`, `collect`, `count`, `for` or another consumer asks for items. A chain left without one does nothing, and the compiler warns you.

<!-- second-example -->
```rust
// Your own iterator: say what an item is and write `next`. None means done.
pub struct Frames {
    fps: u64,
    index: u64,
    end_ms: u64,
}

impl Iterator for Frames {
    type Item = u64; // the ms where each frame starts

    fn next(&mut self) -> Option<u64> {
        let ms = self.index * 1_000 / self.fps;
        if ms >= self.end_ms {
            return None;
        }
        self.index += 1;
        Some(ms)
    }
}

let f = Frames { fps: 4, index: 0, end_ms: 1_000 };
// next alone was enough: every adapter now works on Frames.
let odd: Vec<u64> = f.skip(1).step_by(2).collect(); // [250, 750]

// Returning a chain without building a Vec: name it with impl Iterator.
// In edition 2024 it may borrow `cues` with no extra syntax.
pub fn long_texts(cues: &[Cue], min: u64) -> impl Iterator<Item = &str> {
    cues.iter()
        .filter(move |c| c.end_ms - c.start_ms >= min)
        .map(|c| c.text.as_str())
}
```

`type Item` is an associated type: each iterator has exactly one item type, so you write `Iterator<Item = u64>`, not a generic parameter. `move` on the filter closure copies `min` in, because the iterator outlives the call.
