// Keeping parsed blocks after their source text is dropped
#[test]
fn outlives_source() {
    let blocks = {
        let src = String::from("1\n00:00:01,000 --> 00:00:02,000\nhi\n");
        life_mixed::parse_blocks(&src).unwrap()
    };
    assert_eq!(blocks.len(), 1);
}
