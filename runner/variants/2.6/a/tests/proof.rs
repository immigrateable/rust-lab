use variant::Script;

fn line(t: &str, rest: Script) -> Script {
    Script::Line(t.to_string(), Box::new(rest))
}

#[test]
fn builds_in_order() {
    assert_eq!(
        Script::from_lines(&["a", "b"]),
        line("a", line("b", Script::End))
    );
    assert_eq!(Script::from_lines(&[]), Script::End);
}

#[test]
fn len_and_texts() {
    let s = line("one", line("two", line("three", Script::End)));
    assert_eq!(s.len(), 3);
    assert!(!s.is_empty());
    assert_eq!(s.texts(), ["one", "two", "three"]);
    assert!(Script::End.is_empty());
    assert_eq!(Script::End.len(), 0);
}

#[test]
fn long_chain() {
    let words: Vec<String> = (0..2_000).map(|i| i.to_string()).collect();
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    let s = Script::from_lines(&refs);
    assert_eq!(s.len(), 2_000);
    assert_eq!(s.texts()[1_999], "1999");
}
