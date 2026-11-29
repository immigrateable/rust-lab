use variant::sum_squares;

#[test]
fn sums() {
    assert_eq!(sum_squares(vec![1, 2, 3], 2), 14);
    assert_eq!(sum_squares(vec![], 3), 0);
    assert_eq!(sum_squares(vec![5], 0), 25);
    let jobs: Vec<u64> = (1..=1_000).collect();
    assert_eq!(sum_squares(jobs, 8), (1..=1_000u64).map(|n| n * n).sum());
}
