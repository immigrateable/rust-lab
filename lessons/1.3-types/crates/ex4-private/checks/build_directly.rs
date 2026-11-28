// Building a Cue with its fields directly, skipping Cue::new
#[test]
fn build_directly() {
    let _ = types_cue::Cue {
        start_ms: 9,
        end_ms: 1,
        text: String::new(),
    };
}
