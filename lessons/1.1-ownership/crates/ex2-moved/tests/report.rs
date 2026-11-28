testkit::install_counting_allocator!();

use own_moved::{count_long, report};

fn names() -> Vec<String> {
    vec!["Ana".to_string(), "Bruno".to_string(), "Chi".to_string()]
}

#[test]
fn report_counts_and_joins() {
    assert_eq!(report(names()), (1, "Ana, Bruno, Chi".to_string()));
}

#[test]
fn count_long_borrows() {
    let n = names();
    assert_eq!(count_long(&n), 1);
    assert_eq!(n.len(), 3, "caller keeps the names");
}

#[test]
fn report_allocates_only_the_joined_string() {
    let n = names();
    let (_, allocs) = testkit::count_allocs(|| report(n));
    assert_eq!(allocs, 1, "only `join` should allocate; borrowing is free");
}
