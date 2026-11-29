use http_parsons::{Cue, fetch_cues};
use testkit::http::{Response, serve};

#[tokio::test]
async fn gets_cues() {
    let base = serve(|req| match req.path.as_str() {
        "/cues" => Response::new(200, r#"[{"ms":1000,"text":"Hi"},{"ms":2000,"text":"Bye"}]"#),
        _ => Response::new(404, ""),
    });
    let cues = fetch_cues(&base).await.unwrap();
    assert_eq!(
        cues,
        [
            Cue {
                ms: 1000,
                text: "Hi".into()
            },
            Cue {
                ms: 2000,
                text: "Bye".into()
            }
        ]
    );
}

#[tokio::test]
async fn error_status_is_err() {
    let base = serve(|_| Response::new(500, "oops"));
    let err = fetch_cues(&base).await.unwrap_err();
    assert_eq!(err.status().map(|s| s.as_u16()), Some(500));
}
