// Building a backwards Span directly, skipping Span::new
#[test]
fn build() {
    let _ = variant::Span {
        start_ms: 5,
        end_ms: 1,
    };
}
