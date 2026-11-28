# 1.1 Ownership and borrowing

**TL;DR:** every value has one owner. Passing it moves it. To let code use a value without taking it, lend it: `&` to read, `&mut` to change. Many readers or one writer, never both.

## The idea

JS shares objects freely and a garbage collector cleans up. Rust has no garbage collector: the compiler tracks who owns each value and frees it when the owner ends.

| You write | What happens to `title: String` |
| --- | --- |
| `let t = title;` | **moved**: `title` is gone, `t` owns it |
| `show(title)` with `fn show(t: String)` | moved into `show`, freed when it returns |
| `show(&title)` with `fn show(t: &str)` | **borrowed**: `title` still yours afterwards |
| `edit(&mut title)` with `fn edit(t: &mut String)` | mutably borrowed: `edit` may change it |

Integers, bools and chars are `Copy`: assigning copies them, nothing moves.

```text
title ──owns──▶ [heap: "Dub night"]
   &title  ──reads──▶   (many at once is fine)
   &mut title ─writes─▶ (only one, and no readers meanwhile)
```

## Worked example

```rust
/// Reads only: borrow a slice. Callers keep their Vec.
fn total_len(lines: &[String]) -> usize {
    let mut n = 0;
    for line in lines {          // `line` is &String: borrowed
        n += line.len();
    }
    n
}

/// Changes in place: borrow mutably, loop with iter_mut.
fn shout(lines: &mut [String]) {
    for line in lines.iter_mut() {
        line.push('!');
    }
}

/// Takes items out from behind &mut without copying: mem::take.
fn drain_all(lines: &mut Vec<String>) -> Vec<String> {
    std::mem::take(lines)        // `lines` is left as an empty Vec
}

fn main() {
    let mut lines = vec![String::from("hola"), String::from("adiós")];
    println!("{}", total_len(&lines));   // lend
    shout(&mut lines);                   // lend mutably
    let all = drain_all(&mut lines);     // move out, no copy
    println!("{all:?} {lines:?}");
}
```

Fixing borrow errors, in order of preference:

1. Borrow instead of moving (`&x`, `&mut x`).
2. Restructure so borrows don't overlap (use the value first, then change it).
3. Move out on purpose (`std::mem::take`, `std::mem::replace`).
4. `.clone()` copies the heap data. It's banned in this lesson.

<!-- second-example -->
```rust
let mut v = vec![String::from("a")];

// ✗ borrow still alive when we push
let first = &v[0];
v.push(String::from("b"));   // error[E0502]
println!("{first}");

// ✓ use the borrow first, then change v
let first = &v[0];
println!("{first}");          // last use of `first`: borrow ends here
v.push(String::from("b"));   // fine
```

Only the order changed. A borrow lasts until its **last use**, so moving the last use earlier ends the conflict.
