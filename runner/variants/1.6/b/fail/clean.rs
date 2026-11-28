// Calling the internal clean helper from outside the crate
#[test]
fn clean() {
    let _ = variant::text::clean("x");
}
