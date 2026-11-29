testkit::install_counting_allocator!();
use testkit::count_allocs;

use variant::Renderer;

#[test]
fn reuses() {
    let cues = [(0, 100, "a"), (50, 150, "b"), (200, 300, "c")];
    let mut r = Renderer::new();
    assert_eq!(r.render(&cues, 60), "a | b");
    let (len, n) = count_allocs(|| r.render(&cues, 70).len());
    assert_eq!((len, n), (5, 0));
    assert_eq!(r.render(&cues, 180), "");
}
