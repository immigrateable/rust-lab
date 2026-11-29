use dom_mixed::Overlay;

#[test]
fn reports_only_changes() {
    let mut o = Overlay::default();
    assert_eq!(o.next(None), None);
    assert_eq!(o.next(Some("a".into())), Some(Some("a".into())));
    assert_eq!(o.next(Some("a".into())), None);
    assert_eq!(o.next(Some("b".into())), Some(Some("b".into())));
    assert_eq!(o.next(None), Some(None));
    assert_eq!(o.next(None), None);
}
