// Reaching into the private `timing` module from outside the crate
#[test]
fn private_timing() {
    let _ = mod_parsons::timing::shift(1, 1);
}
