use feat_fix::{Cue, summary};

#[test]
fn summary_in_this_build() {
    let cues = [
        Cue {
            ms: 1,
            text: "a".into(),
        },
        Cue {
            ms: 2,
            text: "b".into(),
        },
    ];
    let want = if cfg!(feature = "json") {
        "2 cues\n[[1,\"a\"],[2,\"b\"]]"
    } else {
        "2 cues"
    };
    assert_eq!(summary(&cues), want);
}
