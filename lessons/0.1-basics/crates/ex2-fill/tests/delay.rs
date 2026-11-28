use basics_fill::describe_delay;

#[test]
fn early() {
    assert_eq!(describe_delay(-5), "early");
}

#[test]
fn on_time() {
    assert_eq!(describe_delay(0), "on time");
}

#[test]
fn slightly_late_edges() {
    assert_eq!(describe_delay(1), "slightly late");
    assert_eq!(describe_delay(500), "slightly late");
}

#[test]
fn late() {
    assert_eq!(describe_delay(501), "late");
}
