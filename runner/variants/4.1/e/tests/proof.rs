use variant::Track;

#[test]
fn lines() {
    let t = Track::from_lines(vec!["a".into(), " ".into(), "b".into()]);
    assert_eq!(t.len(), 2);
    assert_eq!(t.get(1).as_deref(), Some("b"));
    assert_eq!(t.get(2), None);
    assert!(Track::from_lines(Vec::new()).is_empty());
}
