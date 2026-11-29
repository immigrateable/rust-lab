# 2.6 Box, Rc and RefCell

**TL;DR:** Three wrappers for when plain ownership doesn't fit. `Box<T>` puts one value on the heap with one owner: use it for recursive types and for `dyn Trait` values. `Rc<T>` lets several owners share one value; it is freed when the last owner goes. `RefCell<T>` lets you change a value through a shared reference, checking the borrow rules at run time instead of compile time. `Rc<RefCell<T>>` is the shared, changeable object you know from JavaScript.

## The idea

| JavaScript | Rust |
| --- | --- |
| Every object lives on the heap; variables hold references | Values live in place; `Box::new(x)` moves one to the heap |
| `{ text, next }` can nest itself freely | A type that contains itself needs `Box`: `Line(String, Box<Script>)` |
| Two arrays can hold the same object | `Rc<Cue>`: `Rc::clone(&cue)` adds an owner, no copy of the Cue |
| Anyone holding the object can change it | `Rc` only hands out `&`. Wrap it: `Rc<RefCell<T>>`, then `.borrow_mut()` |
| `[srt, vtt]` of different classes | `Vec<Box<dyn Format>>` |

Which one:

1. One owner, but the value must be on the heap (recursive type, `dyn Trait`): `Box<T>`.
2. Several owners, read-only: `Rc<T>`.
3. Change it through `&self` or through an `Rc`: `RefCell<T>` (or `Cell<T>` for small `Copy` values like counters).
4. Several owners that all change it: `Rc<RefCell<T>>`.

`RefCell` keeps the same rule as references, many readers or one writer, but checks it while the program runs. Break it and you get a panic, `already borrowed: BorrowMutError`, instead of a compile error. Keep each borrow short.

## Worked example

```rust
use std::cell::RefCell;
use std::rc::Rc;

// Box: a recursive timing expression. Box gives each part a fixed size.
pub enum Expr {
    Ms(u64),
    Add(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn eval(&self) -> u64 {
        match self {
            Expr::Ms(n) => *n,
            Expr::Add(a, b) => a.eval() + b.eval(),
        }
    }
}

let e = Expr::Add(Box::new(Expr::Ms(1_000)), Box::new(Expr::Ms(500)));
assert_eq!(e.eval(), 1_500);

// Rc: two tracks share one cue.
pub struct Cue {
    pub text: String,
}
let hi = Rc::new(Cue { text: "hi".to_string() });
let english = vec![Rc::clone(&hi)];
let draft = vec![Rc::clone(&hi)];
assert_eq!(Rc::strong_count(&hi), 3); // hi, english, draft

// Rc<RefCell>: two players write to one log.
pub type Log = Rc<RefCell<Vec<String>>>;
let log: Log = Rc::new(RefCell::new(Vec::new()));
let ana = Rc::clone(&log);
ana.borrow_mut().push("Ana: hi".to_string());
assert_eq!(log.borrow().len(), 1);

// Keep borrows short: this ends the read before the write.
let empty = log.borrow().is_empty();
if empty {
    log.borrow_mut().push("(nothing yet)".to_string());
}
```

A `Ref` from `borrow()` lives until the end of its statement or its variable's scope. You can't return a `&` into it from a function (E0515): return an owned copy (`.cloned()`) instead.

<!-- second-example -->
```rust
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

// Box<dyn Trait>: pick a type at run time.
pub trait Format {
    fn render(&self, text: &str) -> String;
}
pub struct Srt;
pub struct Plain;
impl Format for Srt {
    fn render(&self, text: &str) -> String { format!("1\n{text}\n") }
}
impl Format for Plain {
    fn render(&self, text: &str) -> String { text.to_string() }
}
pub fn format_for(name: &str) -> Option<Box<dyn Format>> {
    match name {
        "srt" => Some(Box::new(Srt)),
        "plain" => Some(Box::new(Plain)),
        _ => None,
    }
}

// Cell: a counter changed through &self.
pub struct Player {
    plays: Cell<u32>,
}
impl Player {
    pub fn play(&self) { self.plays.set(self.plays.get() + 1); }
}

// Weak: a child points back without owning its parent.
pub struct Scene {
    pub name: String,
    pub act: RefCell<Weak<Act>>,
}
pub struct Act {
    pub name: String,
}
let act = Rc::new(Act { name: "Act 1".to_string() });
let scene = Scene { name: "Opening".to_string(), act: RefCell::new(Weak::new()) };
*scene.act.borrow_mut() = Rc::downgrade(&act);
assert_eq!(scene.act.borrow().upgrade().map(|a| a.name.clone()), Some("Act 1".to_string()));
drop(act);
assert!(scene.act.borrow().upgrade().is_none()); // the act is gone
```
