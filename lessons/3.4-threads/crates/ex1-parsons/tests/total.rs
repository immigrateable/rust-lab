use threads_parsons::total_len;

fn chunk(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn sums_all_chunks() {
    let chunks = vec![chunk(&["ab", "c"]), chunk(&[]), chunk(&["hello"])];
    assert_eq!(total_len(&chunks), 8);
    assert_eq!(total_len(&[]), 0);
}

#[test]
fn many_chunks() {
    let chunks: Vec<Vec<String>> = (0..64).map(|i| vec!["x".repeat(i)]).collect();
    assert_eq!(total_len(&chunks), (0..64).sum::<usize>());
}
