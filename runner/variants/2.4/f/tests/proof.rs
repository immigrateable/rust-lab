use variant::{fits, running_end};

#[test]
fn running_ends() {
    assert_eq!(running_end(&[500, 1_000, 250]), [500, 1_500, 1_750]);
    assert_eq!(running_end(&[0, 7]), [0, 7]);
    assert!(running_end(&[]).is_empty());
}

#[test]
fn how_many_fit() {
    let d = [500, 1_000, 250, 2_000];
    assert_eq!(fits(&d, 1_750), 3);
    assert_eq!(fits(&d, 1_749), 2);
    assert_eq!(fits(&d, 499), 0);
    assert_eq!(fits(&d, 10_000), 4);
    assert_eq!(fits(&[], 5), 0);
    // stops at the first that doesn't fit, even if a later one is short
    assert_eq!(fits(&[100, 900, 1], 500), 1);
}
