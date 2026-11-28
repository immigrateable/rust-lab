use variant::{Cue, Shift, shift_twice};

fn cue(start_ms: u64, end_ms: u64) -> Cue {
    Cue { start_ms, end_ms }
}

#[test]
fn one_cue() {
    let mut c = cue(1_000, 2_000);
    c.shift(-1_500);
    assert_eq!(c, cue(0, 500));
}

#[test]
fn nested_vecs() {
    let mut v = vec![vec![cue(0, 100)], vec![cue(500, 900), cue(1_000, 1_100)]];
    shift_twice(&mut v, 250);
    assert_eq!(
        v,
        vec![
            vec![cue(500, 600)],
            vec![cue(1_000, 1_400), cue(1_500, 1_600)]
        ]
    );
}
