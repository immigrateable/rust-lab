use variant::class_names;

#[test]
fn classes() {
    assert_eq!(class_names(false, None), "rustdub");
    assert_eq!(
        class_names(true, Some("Ana")),
        "rustdub rustdub-song rustdub-speaker-ana"
    );
    assert_eq!(
        class_names(false, Some("BEN")),
        "rustdub rustdub-speaker-ben"
    );
}
