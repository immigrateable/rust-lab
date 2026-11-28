use variant::{Clip, Span};

#[test]
fn span() {
    assert_eq!(
        Span {
            start_ms: 1_500,
            end_ms: 2_000
        }
        .to_string(),
        "1.500s-2.000s"
    );
    assert_eq!(
        Span {
            start_ms: 7,
            end_ms: 61_050
        }
        .to_string(),
        "0.007s-61.050s"
    );
}

#[test]
fn clip() {
    let c = Clip {
        name: "intro".into(),
        span: Span {
            start_ms: 0,
            end_ms: 900,
        },
    };
    assert_eq!(format!("{c}"), "intro (0.000s-0.900s)");
}
