use variant::prelude::*;

#[test]
fn prelude_works() {
    let mut cues = vec![Cue { start_ms: 100 }, Cue { start_ms: 900 }];
    shift_all(&mut cues, -500);
    assert_eq!(cues, [Cue { start_ms: 0 }, Cue { start_ms: 400 }]);
}
