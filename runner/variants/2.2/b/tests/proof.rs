use variant::Stack;

#[test]
fn basics() {
    let mut s = Stack::new();
    assert!(s.is_empty());
    s.push("intro");
    s.push("escena 2");
    assert_eq!((s.len(), s.peek()), (2, Some(&"escena 2")));
    assert_eq!(s.render(), "intro > escena 2");
    assert_eq!(s.pop(), Some("escena 2"));
    assert_eq!(s.pop(), Some("intro"));
    assert_eq!(s.pop(), None);
    assert_eq!(s.render(), "");
}

#[test]
fn any_type() {
    let mut s: Stack<Vec<u8>> = Stack::new();
    s.push(vec![1]);
    assert_eq!(s.peek(), Some(&vec![1]));
}
