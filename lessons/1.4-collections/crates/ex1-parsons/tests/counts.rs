use coll_parsons::word_counts;

#[test]
fn counts_words() {
    let c = word_counts("sí no sí sí");
    assert_eq!(c.get("sí"), Some(&3));
    assert_eq!(c.get("no"), Some(&1));
    assert_eq!(c.len(), 2);
}

#[test]
fn empty_text() {
    assert!(word_counts("   ").is_empty());
}
