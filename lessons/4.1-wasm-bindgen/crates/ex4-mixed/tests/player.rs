use wasm_mixed::Player;

#[test]
fn parses_and_finds() {
    let p = Player::parse("1000|2500|Hello there\n\n3000|4000|Bye").unwrap();
    assert_eq!(p.count(), 2);
    assert_eq!(p.text_at(1_000).as_deref(), Some("Hello there"));
    assert_eq!(p.text_at(2_500), None);
    assert_eq!(p.text_at(3_999).as_deref(), Some("Bye"));
    assert_eq!(Player::parse("").unwrap().count(), 0);
}

#[test]
fn errors() {
    assert_eq!(
        Player::parse("1|2|a\nx|2|b").err().as_deref(),
        Some("line 2: bad time")
    );
    assert_eq!(
        Player::parse("1|2").err().as_deref(),
        Some("line 1: bad time")
    );
    assert_eq!(
        Player::parse("\n5|2|a").err().as_deref(),
        Some("line 2: end before start")
    );
}
