# 2.5 Lifetimes

**TL;DR:** A lifetime is a name for how long a borrow is valid. You never set it; you only describe how the references in a signature or struct relate, so the compiler can check every caller. Most of the time elision writes them for you. You write `'a` when a function takes two or more references and returns one, when a struct holds a reference, and when a method's result should borrow from something other than `self`.

## The idea

| JavaScript | Rust |
| --- | --- |
| A string you hold stays alive as long as anything points at it (the GC) | A `&str` is valid only while its owner is; the compiler proves it at build time |
| `function longer(a, b) { ... }` | `fn longer<'a>(a: &'a str, b: &'a str) -> &'a str`: the result lives no longer than the shorter of `a` and `b` |
| `{ text: line.slice(5) }` makes a new string | `Line { text: &raw[5..] }` points into `raw`, so `Line<'a>` can't outlive `raw` |
| Returning a local is always fine | Return the owned value (`String`); a reference to a local would dangle (E0515) |

Elision, the rules that write lifetimes for you:

1. Each input reference gets its own lifetime.
2. With exactly one input reference, the output borrows from it: `fn trim(s: &str) -> &str`.
3. With `&self` or `&mut self`, the output borrows from self.

Anything else that returns a reference needs a name: E0106 "missing lifetime specifier".

## Worked example

```rust
pub struct Cue {
    pub speaker: String,
    pub text: String,
}

// Two inputs, and the result can be either: one name for both.
pub fn text_or<'a>(cue: Option<&'a Cue>, fallback: &'a str) -> &'a str {
    cue.map_or(fallback, |c| c.text.as_str())
}

// The result comes only from `cues`: `who` gets no name, so the caller may drop it.
pub fn said_by<'a>(cues: &'a [Cue], who: &str) -> Vec<&'a str> {
    cues.iter()
        .filter(|c| c.speaker == who)
        .map(|c| c.text.as_str())
        .collect()
}

// A struct that holds a reference declares the lifetime and passes it on.
pub struct Line<'a> {
    pub speaker: &'a str,
    pub text: &'a str,
}

// One input: elision ties the Line to `raw`. `'_` writes that out.
pub fn parse_line(raw: &str) -> Option<Line<'_>> {
    let (speaker, text) = raw.split_once(':')?;
    Some(Line { speaker: speaker.trim(), text: text.trim() })
}

let raw = String::from("Ana: hi");
let line = parse_line(&raw).unwrap();
drop(raw);
// println!("{}", line.text); // E0505: `raw` was moved/dropped while `line` borrows it
```

Lifetimes never make anything live longer. When the compiler says a borrow doesn't live long enough, either keep the owner alive longer, or stop borrowing and own the data (`String`, `Vec`, `.to_string()`).

<!-- second-example -->
```rust
// A view over cues someone else owns.
pub struct Track<'a> {
    cues: &'a [Cue],
}

impl<'a> Track<'a> {
    pub fn new(cues: &'a [Cue]) -> Self {
        Track { cues }
    }

    // Elided, `-> Option<&Cue>` would borrow the Track (rule 3).
    // `'a` says the cue comes from the slice, so it outlives the Track.
    pub fn first_by(&self, who: &str) -> Option<&'a Cue> {
        self.cues.iter().find(|c| c.speaker == who)
    }

    // A lifetime of the method's own, when the result comes from an argument.
    pub fn pick<'t>(&self, texts: &'t [String], i: usize) -> Option<&'t str> {
        texts.get(i).map(String::as_str)
    }
}

let cues = vec![/* ... */];
let ana = {
    let t = Track::new(&cues);
    t.first_by("Ana")
}; // the Track is gone; `ana` still borrows `cues`, which is fine

// 'static: valid for the whole run. String literals live in the binary.
pub fn label(music: bool) -> &'static str {
    if music { "[music]" } else { "[sound]" }
}
```

Pick the lifetime by asking "where does the returned reference point?" Name that source and nothing else. Tying the result to more inputs than it needs compiles, but then callers must keep all of them alive.
