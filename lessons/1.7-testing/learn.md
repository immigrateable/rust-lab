# 1.7 Writing tests that catch bugs

**TL;DR:** a test is only as good as the bugs it catches. Rust has three kinds: unit tests next to the code, integration tests in `tests/`, and doc tests in `///` examples. `cargo-mutants` plants small bugs and checks your tests notice. This course asks for 70%.

## The idea

| Kind | Where | Sees | Use for |
| --- | --- | --- | --- |
| Unit | `#[cfg(test)] mod tests` in the same file | private items too | small pieces, edge cases |
| Integration | `tests/*.rs` | only the public API | how users call your crate |
| Doc test | ```` ``` ```` block in `///` | public API | examples that stay true |

**Mutation testing**: cargo-mutants changes your code one tweak at a time (`>` becomes `>=`, a body becomes `0`, `&&` becomes `||`) and runs your tests. If they still pass, that bug would have slipped through: a *missed* mutant.

Where bugs hide, so where to test:

- **Boundaries:** for `x > 100`, test 100 and 101.
- **Each branch:** every `if`, every `match` arm.
- **Empty and odd input:** `""`, `&[]`, 0, negative numbers.
- **Errors:** `assert!(f(bad).is_err())`.
- **Real values, not "doesn't crash":** `assert_eq!(f(x), expected)`.

## Worked example

```rust
/// Is the dub line late? Late means more than 500 ms behind.
///
/// ```
/// assert!(!subkit::is_late(500));   // doc test: the boundary is not late
/// assert!(subkit::is_late(501));
/// ```
pub fn is_late(delay_ms: u32) -> bool {
    delay_ms > 500
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries() {
        assert!(!is_late(0));
        assert!(!is_late(500));   // kills the `>` → `>=` mutant
        assert!(is_late(501));    // kills "always false"
    }
}
```

Run `course check` to get the score. To see the survivors yourself: `cargo mutants -p <crate>`, then open `mutants.out/missed.txt`.

<!-- second-example -->
```rust
// ✗ runs the code but checks almost nothing: most mutants survive
#[test]
fn works() {
    let v = clamp_volume(42);
    assert!(v <= 100);
}

// ✓ checks exact results on both sides of each limit
#[test]
fn clamps() {
    assert_eq!(clamp_volume(-1), 0);
    assert_eq!(clamp_volume(0), 0);
    assert_eq!(clamp_volume(100), 100);
    assert_eq!(clamp_volume(101), 100);
    assert_eq!(clamp_volume(42), 42);
}
```

Same function, same lines covered. The second kills mutants because it pins exact values at the edges.
