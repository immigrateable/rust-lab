# 0.1 Rust basics for JS developers

**TL;DR:** `let` can't change unless `mut`, types are checked before anything runs, a block's last expression is its value, and compiler errors tell you the fix.

## The idea: what you know from JS, made strict

| JS | Rust |
| --- | --- |
| `const x = 5` | `let x = 5;` (can't change) |
| `let x = 5` | `let mut x = 5;` |
| `number` | `i32`, `u32`, `u64`, `f64`: you pick the size |
| `function f(a) { return a + 1 }` | `fn f(a: i32) -> i32 { a + 1 }` |
| `c ? a : b` | `if c { a } else { b }` |
| `for (let i = 0; i < n; i++)` | `for i in 0..n` |
| `console.log(x)` | `println!("{x}")` or `dbg!(x)` |

## Worked example

```rust
fn grade(score: u32) -> &'static str {
    if score >= 90 {
        "A"            // no semicolon: this is the value
    } else if score >= 50 {
        "pass"
    } else {
        "retry"
    }
}

fn main() {
    let mut total = 0;           // mut: changed below
    for s in [95, 40, 70] {
        total += s;
        println!("{s} -> {}", grade(s));
    }
    dbg!(total);                 // prints file, line and value
}
```

`&'static str` means "text baked into the program". Lesson 1.2 covers text properly.

## Reading a compiler error

```text
error[E0384]: cannot assign twice to immutable variable `count`
 --> src/main.rs:3:5                      <- file:line:column
2 |     let count = 0;
  |         ----- help: consider making this binding mutable: `mut count`
3 |     count += 1;
  |     ^^^^^^^^^^ cannot assign twice to immutable variable
```

Read in order: the code (`E0384`), the `-->` location, the `help:` line. `rustc --explain E0384` prints a full page about it.

`course check` runs tests, clippy and rustfmt for you. Clippy also teaches idioms: it prefers `n.is_multiple_of(3)` over `n % 3 == 0`.

<!-- second-example -->
```rust
fn double(x: i32) -> i32 {
    x * 2      // block's value -> returned
}

fn double_broken(x: i32) -> i32 {
    x * 2;     // a statement: the block's value is () -> error E0308
}
```

The only difference is the `;`. Blocks are expressions: the last line without `;` is the result.
