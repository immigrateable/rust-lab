use variant::pipeline;

fn lines(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn parses_doubles_in_order() {
    assert_eq!(
        pipeline(lines(&["1", " 2 ", "x", "-3", "", "40"])),
        [2, 4, -6, 80]
    );
    assert!(pipeline(Vec::new()).is_empty());
    let many: Vec<String> = (0..5_000).map(|i| i.to_string()).collect();
    let out = pipeline(many);
    assert_eq!(out.len(), 5_000);
    assert!(out.windows(2).all(|w| w[1] == w[0] + 2));
}
