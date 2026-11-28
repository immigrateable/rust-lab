use test_speaker::busiest_speaker;

#[test]
fn most_lines_wins() {
    let lines = [("ZOE", "a"), ("ANA", "b"), ("ZOE", "c")];
    assert_eq!(busiest_speaker(&lines), Some("ZOE"));
}

#[test]
fn tie_goes_alphabetical() {
    let lines = [("ZOE", "a"), ("ANA", "b")];
    assert_eq!(busiest_speaker(&lines), Some("ANA"));
}

#[test]
fn empty() {
    assert_eq!(busiest_speaker(&[]), None);
}
