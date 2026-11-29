use std::collections::HashMap;
use threads_mixed::word_counts;

fn plain(texts: &[&str]) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for t in texts {
        for w in t.split_whitespace() {
            *m.entry(w.to_lowercase()).or_insert(0) += 1;
        }
    }
    m
}

#[test]
fn matches_single_threaded() {
    let texts = ["Hello there", "hello HELLO you", "", "there we go"];
    for threads in [0, 1, 2, 3, 4, 10] {
        assert_eq!(
            word_counts(&texts, threads),
            plain(&texts),
            "threads = {threads}"
        );
    }
    assert_eq!(word_counts(&texts, 2)["hello"], 3);
}

#[test]
fn empty_and_big() {
    assert!(word_counts(&[], 4).is_empty());
    let big: Vec<String> = (0..2_000).map(|i| format!("w{} common", i % 7)).collect();
    let refs: Vec<&str> = big.iter().map(String::as_str).collect();
    assert_eq!(word_counts(&refs, 8), plain(&refs));
}
