# 1.2 Strings and slices

**TL;DR:** `String` owns text, `&str` borrows a view of it. Take `&str` in parameters. Text is UTF-8, so positions are bytes and one character can be 1 to 4 bytes. Slice only on character boundaries.

## The idea

| Type | Owns? | Typical use |
| --- | --- | --- |
| `String` | yes, heap, growable | building or storing text |
| `&str` | no, a view (pointer + length) | reading text, returning a piece of input |

```text
let s = String::from("Café olé");
bytes:  C  a  f  é    ␠  o  l  é
index:  0  1  2  3 4  5  6  7  8 9      é = 2 bytes (3..5)
&s[0..3]  -> "Caf"      ok
&s[0..4]  -> panic: byte 4 is inside 'é'
```

Methods that return borrowed slices (no copy): `trim`, `split_whitespace`, `split`, `split_once`, `lines`, `strip_prefix`, `strip_suffix`.
Methods that allocate a new String: `to_uppercase`, `replace`, `format!`, `to_string`.

## Worked example

```rust
/// Speaker name before ':' in "ANA: hola", borrowed. No allocation.
fn speaker(line: &str) -> Option<&str> {
    let (name, _rest) = line.split_once(':')?;
    let name = name.trim();
    if name.is_empty() { None } else { Some(name) }
}

/// First `n` characters (not bytes), borrowed.
fn first_chars(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((byte_pos, _)) => &s[..byte_pos],
        None => s,                 // shorter than n chars: all of it
    }
}

/// Builds new text with exactly one allocation.
fn shout(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 1);
    out.push_str(s);
    out.push('!');
    out
}
```

`?` on an `Option` returns `None` early. Lesson 1.5 covers it fully.

<!-- second-example -->
```rust
let title = "¿Qué?";              // ¿ and é take 2 bytes each

title.len()                        // 7 bytes
title.chars().count()              // 5 characters

&title[..2]                        // "¿": bytes 0..2, a boundary
// &title[..1]                     // panic: inside "¿"

let (pos, _) = title.char_indices().nth(2).unwrap();
&title[..pos]                      // "¿Q": safe, pos is a boundary
```

Same text, two ways to count. Byte positions are what slicing uses; `char_indices` converts characters to byte positions.
