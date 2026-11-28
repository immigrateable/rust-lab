# 1.3 Structs, enums and matching

**TL;DR:** structs group data, enums say "one of these", and `match` must handle every case. Design types so impossible states can't be built, and the compiler checks your logic for you.

## The idea

JS uses objects with flags (`{ playing: true, pausedAt: null }`), and nothing stops `{ playing: true, pausedAt: 5 }`. Rust enums carry data per case, so each state has exactly the fields it needs:

```rust
enum Player {
    Stopped,
    Playing { at_ms: u64 },
    Paused { at_ms: u64 },
}
```

A Stopped player has no position at all. You can't forget to check it, and you can't set it by mistake.

| Tool | Use |
| --- | --- |
| `match x { ... }` | handle every case; the compiler checks you covered them all |
| `if let Some(v) = x { ... }` | handle one case, ignore the rest |
| `let Some(v) = x else { return ... };` | unwrap or leave early |
| `Pat if cond => ...` | a guard: an arm that matches only when cond is true |
| `Mode::Live { lag_ms, .. }` | destructuring: pull fields out by name |

## Worked example

```rust
#[derive(Debug, PartialEq)]
pub struct Cue {
    start_ms: u64,      // private: only this module can set them
    end_ms: u64,
}

impl Cue {
    /// The only way to build a Cue from outside: invalid ranges are refused.
    pub fn new(start_ms: u64, end_ms: u64) -> Option<Cue> {
        if start_ms < end_ms { Some(Cue { start_ms, end_ms }) } else { None }
    }

    pub fn duration_ms(&self) -> u64 {   // &self: read without taking
        self.end_ms - self.start_ms
    }
}

pub enum Event { Play, Pause, End }

pub fn next(p: Player, e: Event) -> Player {
    match (p, e) {
        (_, Event::End) => Player::Stopped,
        (Player::Stopped, Event::Play) => Player::Playing { at_ms: 0 },
        (Player::Playing { at_ms }, Event::Pause) => Player::Paused { at_ms },
        (Player::Paused { at_ms }, Event::Play) => Player::Playing { at_ms },
        (p, _) => p,   // every other pair: unchanged
    }
}
```

Arm order matters: the first match wins, so put specific arms (and guards) before general ones.

<!-- second-example -->
```rust
// ✗ flags: four combinations, two of them nonsense
struct Player { playing: bool, at_ms: Option<u64> }
// Player { playing: true, at_ms: None }  ← compiles, means nothing

// ✓ enum: exactly the three real states
enum Player { Stopped, Playing { at_ms: u64 }, Paused { at_ms: u64 } }
// Player::Playing { }  ← error[E0063]: missing field `at_ms`
```

Same information. With flags, correctness depends on every caller remembering the rules; with the enum, the rule is the type.
