use wasm_parsons::Timer;

#[test]
fn applies_offset() {
    assert_eq!(Timer::new(250).apply(1_000), 1_250);
    assert_eq!(Timer::new(-500).apply(200), 0);
    assert_eq!(Timer::new(10).apply(u32::MAX), u32::MAX);
}
