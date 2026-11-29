use threads_fill::run_workers;

fn jobs(list: &[&str]) -> Vec<String> {
    list.iter().map(|j| j.to_string()).collect()
}

#[test]
fn every_job_logged() {
    let out = run_workers(vec![jobs(&["a", "b"]), jobs(&["c"]), jobs(&[])]);
    assert_eq!(out, ["worker 0: a", "worker 0: b", "worker 1: c"]);
}

#[test]
fn many_workers() {
    let work: Vec<Vec<String>> = (0..20)
        .map(|i| (0..50).map(|j| format!("{i}-{j}")).collect())
        .collect();
    assert_eq!(run_workers(work).len(), 1_000);
}
