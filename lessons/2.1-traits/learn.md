# 2.1 Traits

**TL;DR:** A trait is a named set of methods that a type promises to have, like a TypeScript interface. You write `impl Trait for Type` separately from the type, so you can add traits to types you did not write. Methods with a body are defaults. Standard traits (`Display`, `FromStr`, `From`, `PartialEq`) plug your types into `{}`, `.parse()`, `.into()` and `==`. A list of different types that share a trait is `Vec<Box<dyn Trait>>`.

## The idea

| JavaScript / TypeScript | Rust |
| --- | --- |
| `interface Format { cue(c: Cue): string }` | `trait Format { fn cue(&self, c: &Cue) -> String; }` |
| `class Vtt implements Format { ... }` | `struct Vtt;` then `impl Format for Vtt { ... }` |
| a method on a base class | a default method: a trait method with a body |
| `toString()` | `impl fmt::Display` (and you get `.to_string()` free) |
| `Format[]` holding mixed classes | `Vec<Box<dyn Format>>` |

The type and its trait impls are separate blocks. A type can implement many traits, and a trait can be implemented by many types.

## Worked example

```rust
pub struct Cue {
    pub start_ms: u64,
    pub text: String,
}

pub trait Format {
    /// Required: every format says how one cue looks.
    fn cue(&self, c: &Cue) -> String;

    /// Default: formats get this unless they override it.
    fn header(&self) -> &'static str {
        ""
    }

    /// Default built from the other methods.
    fn file(&self, cues: &[Cue]) -> String {
        let mut out = String::from(self.header());
        for c in cues {
            out.push_str(&self.cue(c));
            out.push_str("\n\n");
        }
        out
    }
}

pub struct Plain;
pub struct Vtt;

impl Format for Plain {
    fn cue(&self, c: &Cue) -> String {
        c.text.clone()
    }
}

impl Format for Vtt {
    fn cue(&self, c: &Cue) -> String {
        format!("{} ms\n{}", c.start_ms, c.text)
    }
    fn header(&self) -> &'static str {
        "WEBVTT\n\n" // overrides the default
    }
}

// Different types in one list: box each one behind the trait.
let formats: Vec<Box<dyn Format>> = vec![Box::new(Plain), Box::new(Vtt)];
for f in &formats {
    print!("{}", f.file(&cues));
}
```

`&self` is the value the method was called on, like `this`. `Box<dyn Format>` means "some type that implements Format, decided at run time". Use plain generics or `impl Format` when every item has the same type (2.2 covers that).

## Standard traits you implement

```rust
use std::fmt;
use std::str::FromStr;

impl fmt::Display for Cue {            // makes "{cue}" and cue.to_string() work
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.start_ms, self.text)
    }
}

impl FromStr for Cue {                 // makes "1500 Hola".parse::<Cue>() work
    type Err = std::num::ParseIntError;
    fn from_str(s: &str) -> Result<Cue, Self::Err> {
        let (ms, text) = s.split_once(' ').unwrap_or((s, ""));
        Ok(Cue { start_ms: ms.parse()?, text: text.into() })
    }
}
```

`#[derive(Debug, Clone, PartialEq)]` writes the obvious version of a trait for you. Write the impl by hand when the obvious version is wrong for your type.

<!-- second-example -->
```rust
// Equality that ignores case and spaces: derive would compare bytes exactly.
pub struct Line(pub String);

impl PartialEq for Line {
    fn eq(&self, other: &Line) -> bool {
        self.0.trim().to_lowercase() == other.0.trim().to_lowercase()
    }
}

assert!(Line(" Hola ".into()) == Line("hola".into()));
```

The orphan rule: you can write `impl Trait for Type` only when the trait or the type is defined in your crate. `impl Display for Vec<Cue>` is refused; wrap it as `struct Cues(Vec<Cue>)` and implement for `Cues`.
