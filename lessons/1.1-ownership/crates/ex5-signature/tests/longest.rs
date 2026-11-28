testkit::install_counting_allocator!();

use own_longest::longest;

#[test]
fn picks_longest() {
    let lines = vec!["ab".to_string(), "abcd".to_string(), "abc".to_string()];
    assert_eq!(longest(&lines), Some("abcd"));
}

#[test]
fn first_wins_ties() {
    let lines = vec!["one".to_string(), "two".to_string()];
    let got = longest(&lines).map(str::as_ptr);
    assert_eq!(
        got,
        Some(lines[0].as_ptr()),
        "tie: return the first, borrowed"
    );
}

#[test]
fn empty_is_none() {
    assert_eq!(longest(&[]), None);
}

#[test]
fn no_allocation() {
    let lines = vec!["x".to_string(), "yy".to_string()];
    let (_, allocs) = testkit::count_allocs(|| longest(&lines).map(str::len));
    assert_eq!(allocs, 0);
}
