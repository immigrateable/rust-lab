use variant::{offset, scale};

#[test]
fn offsets() {
    let later = offset(1_500);
    let earlier = offset(-1_000);
    assert_eq!(later(2_000), 3_500);
    assert_eq!(earlier(2_500), 1_500);
    assert_eq!(earlier(400), 0);
    assert_eq!(offset(0)(7), 7);
}

#[test]
fn scales() {
    let slower = scale(125);
    assert_eq!(slower(1_000), 1_250);
    assert_eq!(scale(50)(999), 499);
    assert_eq!(scale(100)(42), 42);
}

#[test]
fn closures_are_reusable_and_composable() {
    let fps = scale(96);
    let shift = offset(-200);
    let times: Vec<u64> = [1_000, 5_000].into_iter().map(|t| shift(fps(t))).collect();
    assert_eq!(times, [760, 4_600]);
}
