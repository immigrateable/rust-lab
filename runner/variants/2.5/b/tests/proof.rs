use variant::words;

#[test]
fn yields_words() {
    let w: Vec<&str> = words("  Hello  there,\tfriend \n").collect();
    assert_eq!(w, ["Hello", "there,", "friend"]);
    assert_eq!(words("").count(), 0);
    assert_eq!(words("   ").count(), 0);
    assert_eq!(words("one").collect::<Vec<_>>(), ["one"]);
}

#[test]
fn words_outlive_the_iterator() {
    let text = String::from("a bb ccc");
    let first = {
        let mut w = words(&text);
        w.next()
    };
    assert_eq!(first, Some("a"));
    let longest = words(&text).max_by_key(|w| w.len());
    assert_eq!(longest, Some("ccc"));
}

#[test]
fn stays_done() {
    let mut w = words("x");
    assert_eq!(w.next(), Some("x"));
    assert_eq!(w.next(), None);
    assert_eq!(w.next(), None);
}
