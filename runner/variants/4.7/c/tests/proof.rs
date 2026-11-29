use variant::{chunk, unchunk};

#[test]
fn round_trip() {
    let text = "Hello wörld, ünïcode ✓ ".repeat(50);
    let items = chunk(&text, 16);
    assert!(
        items
            .iter()
            .filter(|(k, _)| *k != "cues_n")
            .all(|(_, v)| v.as_str().unwrap().len() <= 16)
    );
    assert_eq!(items["cues_n"].as_u64().unwrap() as usize, items.len() - 1);
    assert_eq!(unchunk(&items).as_deref(), Some(text.as_str()));
    let empty = chunk("", 10);
    assert_eq!(empty["cues_n"], 0);
    assert_eq!(unchunk(&empty).as_deref(), Some(""));
    let mut broken = chunk("abcdefgh", 4);
    broken.remove("cues_1");
    assert_eq!(unchunk(&broken), None);
}
