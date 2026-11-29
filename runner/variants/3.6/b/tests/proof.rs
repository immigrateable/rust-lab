use testkit::http::{Response, serve};
use variant::{NewCue, create};

#[tokio::test]
async fn posts_json() {
    let base = serve(|req| {
        let body: serde_json::Value = serde_json::from_str(&req.body).unwrap_or_default();
        if req.method == "POST" && req.path == "/cues" && body["text"] == "Hi" {
            Response::new(201, format!(r#"{{"id":{}}}"#, body["start_ms"]))
        } else {
            Response::new(400, "")
        }
    });
    let c = reqwest::Client::new();
    assert_eq!(
        create(
            &c,
            &base,
            &NewCue {
                start_ms: 7,
                text: "Hi"
            }
        )
        .await
        .unwrap(),
        7
    );
    assert!(
        create(
            &c,
            &base,
            &NewCue {
                start_ms: 7,
                text: "nope"
            }
        )
        .await
        .is_err()
    );
}
