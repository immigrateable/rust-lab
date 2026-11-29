use threads_fix::shout_all;

#[test]
fn keeps_input_order() {
    let texts: Vec<String> = ["one", "two", "three", "four", "five", "six"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        shout_all(texts),
        [
            ">> ONE", ">> TWO", ">> THREE", ">> FOUR", ">> FIVE", ">> SIX"
        ]
    );
    assert!(shout_all(Vec::new()).is_empty());
}
