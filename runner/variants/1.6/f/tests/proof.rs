use variant::library::Library;
use variant::stats::longest;

#[test]
fn api() {
    let mut lib = Library::new();
    assert_eq!((lib.count(), longest(&lib)), (0, 0));
    lib.add("Coco");
    lib.add("Encanto");
    assert_eq!((lib.count(), longest(&lib)), (2, 7));
}
