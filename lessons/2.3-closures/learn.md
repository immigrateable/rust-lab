# 2.3 Closures

**TL;DR:** A closure is Rust's arrow function: `|x| x + 1`. It can use variables from around it. By default it borrows them; `move` makes it own them, which you need when the closure outlives the function that made it. What a closure does with its captures sets its trait: `Fn` (only reads), `FnMut` (changes them), `FnOnce` (gives them away). Functions take closures with those traits as bounds.

## The idea

| JavaScript | Rust |
| --- | --- |
| `x => x + 1` | `\|x\| x + 1` |
| `(a, b) => { ... }` | `\|a, b\| { ... }` |
| `cues.filter(c => c.ms > min)` | `cues.iter().filter(\|c\| c.ms > min)` |
| captures by reference, always | borrows by default, owns with `move` |
| `function f(cb)` | `fn f(cb: impl Fn(u64) -> bool)` |

Closures can usually skip type annotations: Rust works them out from the first use. Each closure has its own unnamed type, so you name it through a trait: `impl Fn(...)`, a generic `F: Fn(...)`, or `Box<dyn Fn(...)>`.

## Worked example

```rust
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// Fn: the closure only reads `min`.
pub fn long_cues(cues: &[Cue], min: u64) -> Vec<&Cue> {
    cues.iter().filter(|c| c.end_ms - c.start_ms >= min).collect()
}

/// Taking a closure: the bound says how it will be called.
pub fn count_if<T>(items: &[T], pred: impl Fn(&T) -> bool) -> usize {
    let mut n = 0;
    for x in items {
        if pred(x) {
            n += 1;
        }
    }
    n
}

/// FnMut: the closure changes `total`, so the parameter is `mut f`.
pub fn each<F: FnMut(&Cue)>(cues: &[Cue], mut f: F) {
    for c in cues {
        f(c);
    }
}

let mut total = 0;
each(&cues, |c| total += c.text.chars().count());

/// Returning a closure: `move` copies `ms` into it, because `ms` dies here.
pub fn shifter(ms: u64) -> impl Fn(u64) -> u64 {
    move |t| t + ms
}
let later = shifter(1_500);
later(2_000); // 3500
```

## Fn, FnMut, FnOnce

| The closure... | Trait | Can be called |
| --- | --- | --- |
| only reads what it captures | `Fn` | any number of times, even shared |
| changes what it captures | `FnMut` | many times, through `mut` |
| moves a capture out (drops it, returns it) | `FnOnce` | once |

Ask for the loosest one your function can live with: a parameter `F: FnOnce` accepts every closure, `F: Fn` only the read-only ones.

<!-- second-example -->
```rust
// Different closures have different types; Box<dyn Fn> lets one Vec hold them all.
/// One boxed text step. A `type` alias keeps the field readable.
type Step = Box<dyn Fn(&str) -> String>;

pub struct Pipeline {
    steps: Vec<Step>,
}

impl Pipeline {
    pub fn step(mut self, step: impl Fn(&str) -> String + 'static) -> Self {
        self.steps.push(Box::new(step));
        self
    }
    pub fn run(&self, text: &str) -> String {
        self.steps.iter().fold(text.to_string(), |acc, step| step(&acc))
    }
}

let tag = String::from("[ANA] ");
let p = Pipeline { steps: Vec::new() }
    .step(|s| s.trim().to_string())
    .step(move |s| format!("{tag}{s}")); // `move`: the pipeline owns tag now
p.run("  hola "); // "[ANA] hola"
```

`+ 'static` says the closure borrows nothing short-lived, so the Pipeline can keep it as long as it likes. A `move` closure that owns its data meets that.
