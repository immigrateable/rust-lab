use variant::Clip;
use variant::player::{controls::skip, end_of};

#[test]
fn paths_work() {
    let c = Clip {
        at_ms: 1_000,
        len_ms: 500,
    };
    assert_eq!(end_of(&c), 1_500);
    assert_eq!(skip(&c), 1_750);
}
