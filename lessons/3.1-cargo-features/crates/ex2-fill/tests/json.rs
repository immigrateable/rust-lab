#![cfg(feature = "json")]
use feat_fill::{Cue, to_json};

#[test]
fn json_with_the_feature() {
    let cues = [Cue {
        ms: 1,
        text: "a \"b\"".into(),
    }];
    assert_eq!(to_json(&cues), r#"[{"ms":1,"text":"a \"b\""}]"#);
}
