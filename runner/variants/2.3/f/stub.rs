//! Prove 2.3 (variant f)
//!
//! - `then(f, g)`: a closure a -> g(f(a)). Add the generic bounds it needs.
//! - `repeat(f, n)`: a closure x -> f(f(...f(x))), n times; n = 0 gives x back.

pub fn then<A, B, C, F, G>(f: F, g: G) -> impl Fn(A) -> C {
    move |a| todo!()
}

pub fn repeat<F: Fn(u64) -> u64>(f: F, n: usize) -> impl Fn(u64) -> u64 {
    move |x| todo!("{x} {n}")
}
