use variant::Clip;

#[test]
fn checks() {
    assert_eq!(Clip::new("intro", 100, 350).unwrap().length(), 250);
    assert_eq!(Clip::new(" ", 0, 1).err().as_deref(), Some("empty name"));
    assert_eq!(
        Clip::new("x", 5, 1).err().as_deref(),
        Some("end before start")
    );
}
