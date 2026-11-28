# 1.4 Collections

**TL;DR:** pick the collection by the question you ask most. `Vec` for order, `HashMap` for "value of key", `HashSet` for "seen it?", `VecDeque` for queues, `BTreeMap` when you need sorted keys. Asking the wrong one makes code quadratic.

## The idea

| Collection | Good at | Slow at | JS cousin |
| --- | --- | --- | --- |
| `Vec<T>` | push/pop at end, index `v[i]`, iterate in order | `contains`, `remove(0)` (scan/shift n items) | Array |
| `HashMap<K, V>` | get/insert by key, about constant time | order (none) | Map |
| `HashSet<T>` | "is it in there?" constant time | order (none) | Set |
| `VecDeque<T>` | push/pop at **both** ends | — | Array used as a queue |
| `BTreeMap<K, V>` | sorted keys, range queries | slightly slower than HashMap | — |

The **entry API** reads or creates in one step, no double lookup:

```rust
*counts.entry(word).or_insert(0) += 1;      // count
groups.entry(speaker).or_default().push(line); // group into Vec
```

## Worked example

```rust
use std::collections::{BTreeMap, HashSet};

/// Unique speakers in first-seen order: ~n steps, not n².
fn speakers<'a>(lines: &[(&'a str, &'a str)]) -> Vec<&'a str> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for &(speaker, _) in lines {
        if seen.insert(speaker) {          // true only the first time
            out.push(speaker);
        }
    }
    out
}

/// Lines per speaker, speakers sorted.
fn per_speaker<'a>(lines: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for &(speaker, _) in lines {
        *counts.entry(speaker).or_insert(0) += 1;
    }
    counts
}
```

The `'a` ties the output to the input's text; lesson 2.2 explains it. Here it just says "these `&str` borrow from `lines`".

<!-- second-example -->
```rust
// ✗ quadratic: `contains` walks the whole Vec every time
let mut out: Vec<&str> = Vec::new();
for w in words {
    if !out.contains(&w) { out.push(w); }
}

// ✓ linear: the HashSet answers "seen?" in one step
let mut seen = HashSet::new();
let mut out = Vec::new();
for w in words {
    if seen.insert(w) { out.push(w); }
}
```

Same result. On 100k words the first does about 5 billion comparisons; the second about 100k lookups.
