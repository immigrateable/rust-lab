use std::time::{Duration, Instant};
use variant::top_words;

#[test]
fn ranks_with_alphabetical_ties() {
    let got = top_words("b a c a b d a", 3);
    assert_eq!(got, [("a", 3), ("b", 2), ("c", 1)]);
}

#[test]
fn fewer_words_than_k() {
    assert_eq!(top_words("solo", 5), [("solo", 1)]);
}

#[test]
fn fast_on_100k_words() {
    let text: String = (0..100_000).map(|i| format!("w{} ", i % 5_000)).collect();
    let start = Instant::now();
    let got = top_words(&text, 2);
    assert_eq!(got, [("w0", 20), ("w1", 20)]);
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "took {:?}",
        start.elapsed()
    );
}
