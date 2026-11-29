//! 2.6-ex1 · Parsons problem
//!
//! Put these lines inside `Expr::eval` in the right order.
//!
//! ```text
//!             Expr::Add(a, b) => a.eval() + b.eval(),
//!         }
//!             Expr::Max(a, b) => a.eval().max(b.eval()),
//!         match self {
//!             Expr::Ms(n) => *n,
//!             Expr::Scale(e, k) => e.eval() * k,
//! ```

/// A timing expression in milliseconds. `Box` gives the recursive parts a fixed size.
#[derive(Debug)]
pub enum Expr {
    Ms(u64),
    Add(Box<Expr>, Box<Expr>),
    Max(Box<Expr>, Box<Expr>),
    Scale(Box<Expr>, u64),
}

impl Expr {
    pub fn plus(a: Expr, b: Expr) -> Expr {
        Expr::Add(Box::new(a), Box::new(b))
    }

    pub fn longest(a: Expr, b: Expr) -> Expr {
        Expr::Max(Box::new(a), Box::new(b))
    }

    pub fn times(e: Expr, k: u64) -> Expr {
        Expr::Scale(Box::new(e), k)
    }

    /// The value in milliseconds.
    pub fn eval(&self) -> u64 {
        todo!("arrange the lines above")
    }
}
