# 2.2 Generics and trait bounds

**TL;DR:** A generic `T` is a placeholder type, like `<T>` in TypeScript. Unlike TypeScript, Rust lets the body use only what the bounds promise: `T: PartialOrd` allows `>`, `T: Display` allows `{}`. Bounds go inline (`<T: Display>`), in a `where` clause, or as `impl Display`. Structs can be generic too, and an `impl<T: Bound>` block adds methods only for some T.

## The idea

| TypeScript | Rust |
| --- | --- |
| `function first<T>(xs: T[]): T` | `fn first<T>(xs: &[T]) -> &T` |
| `<T extends Comparable>` | `<T: PartialOrd>` |
| `<T extends A & B>` | `<T: A + B>` |
| `class Box<T> { value: T }` | `struct Track<T> { value: T }` |
| types erased at run time | one compiled copy per concrete type (monomorphization) |

A bound is a promise the caller must keep and the body may rely on. Without bounds, the body can only move `T` around or take references to it.

## Worked example

```rust
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

/// The biggest item, or None for an empty slice.
pub fn largest<T: PartialOrd>(xs: &[T]) -> Option<&T> {
    let mut best = xs.first()?;
    for x in xs {
        if x > best {
            best = x;
        }
    }
    Some(best)
}

/// "a, b, c" for anything printable.
pub fn join_all<T: Display>(items: &[T], sep: &str) -> String {
    items.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(sep)
}

/// How often each item appears. HashMap keys need Eq + Hash.
pub fn counts<T>(items: &[T]) -> HashMap<&T, usize>
where
    T: Eq + Hash,
{
    let mut m = HashMap::new();
    for x in items {
        *m.entry(x).or_insert(0) += 1;
    }
    m
}

largest(&[3, 9, 4]);          // Some(&9)
largest(&["pera", "kiwi"]);   // Some(&"pera")
join_all(&[1.5, 2.0], " | ");  // "1.5 | 2"
```

## Generic structs

```rust
/// Items placed on a timeline, in start order.
pub struct Timeline<T> {
    items: Vec<(u64, T)>,
}

impl<T> Timeline<T> {                    // for every T
    pub fn new() -> Self { Timeline { items: Vec::new() } }
    pub fn len(&self) -> usize { self.items.len() }
}

impl<T: Display> Timeline<T> {           // only when T can be printed
    pub fn render(&self) -> String {
        self.items.iter().map(|(ms, x)| format!("{ms}: {x}\n")).collect()
    }
}
```

`Timeline<String>` has `render`; a `Timeline<Vec<u8>>` does not, and calling it is a compile error, not a crash.

<!-- second-example -->
```rust
// Generic over your own trait (2.1): one function for every Format.
pub fn export<F: Format>(f: &F, cues: &[Cue]) -> String {
    f.file(cues)
}
// Same thing, shorter:
pub fn export2(f: &impl Format, cues: &[Cue]) -> String {
    f.file(cues)
}
// And the run-time version, for mixed lists:
pub fn export3(f: &dyn Format, cues: &[Cue]) -> String {
    f.file(cues)
}
```

Pick generics when each call uses one known type; pick `dyn` when one list mixes types.
