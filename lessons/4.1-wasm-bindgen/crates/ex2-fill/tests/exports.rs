use wasm_fill::{cue_count, starts};

#[test]
fn logic() {
    let text = "1000|Hi\nnot a cue\n2500|Bye\nsoon|x\n";
    assert_eq!(cue_count(text), 3);
    assert_eq!(starts(text), [1_000, 2_500]);
    assert!(starts("").is_empty());
}
