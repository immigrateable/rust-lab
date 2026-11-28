// Reading the internal items field from outside
#[test]
fn items() {
    let lib = variant::library::Library::new();
    let _ = lib.items.len();
}
