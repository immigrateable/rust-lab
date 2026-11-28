// Reaching the internal engine module from outside
#[test]
fn engine() {
    let _ = variant::engine::Cue { start_ms: 1 };
}
