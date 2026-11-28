use std::cell::Cell;
use variant::memoize;

#[test]
fn same_answers() {
    let mut double = memoize(|x| x * 2);
    assert_eq!(double(21), 42);
    assert_eq!(double(0), 0);
    assert_eq!(double(21), 42);
}

#[test]
fn calls_once_per_input() {
    let calls = Cell::new(0);
    let mut slow = memoize(|ms| {
        calls.set(calls.get() + 1);
        ms / 1000
    });
    assert_eq!(slow(2_500), 2);
    assert_eq!(slow(2_500), 2);
    assert_eq!(slow(7_000), 7);
    assert_eq!(slow(2_500), 2);
    assert_eq!(calls.get(), 2);
}

#[test]
fn separate_caches() {
    let calls = Cell::new(0);
    let f = |x: u64| {
        calls.set(calls.get() + 1);
        x + 1
    };
    let mut a = memoize(f);
    let mut b = memoize(f);
    a(1);
    b(1);
    a(1);
    assert_eq!(calls.get(), 2);
}
