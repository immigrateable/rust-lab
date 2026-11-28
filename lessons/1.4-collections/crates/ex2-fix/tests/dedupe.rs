use coll_dedupe::dedupe;
use std::time::{Duration, Instant};

#[test]
fn keeps_first_seen_order() {
    let items: Vec<String> = ["b", "a", "b", "c", "a"].map(String::from).to_vec();
    assert_eq!(dedupe(&items), ["b", "a", "c"]);
}

#[test]
fn fifty_thousand_items_fast() {
    let items: Vec<String> = (0..50_000).map(|i| format!("cue-{}", i % 40_000)).collect();
    let start = Instant::now();
    let out = dedupe(&items);
    assert_eq!(out.len(), 40_000);
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "took {:?}: still quadratic?",
        start.elapsed()
    );
}
