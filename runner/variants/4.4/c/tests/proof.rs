// Prove 4.4 is graded by your own tests in src/lib.rs (run natively, in wasm, and by
// cargo-mutants). This file only checks the public API still exists.
#[test]
fn api_exists() {
    let _ = variant::clamp_speed;
}
