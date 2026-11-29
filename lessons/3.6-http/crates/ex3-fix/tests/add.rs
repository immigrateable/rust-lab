use http_fix::{ApiError, NewCue, add_cue};
use reqwest::Client;
use testkit::http::{Response, serve};

fn server() -> String {
    serve(|req| {
        if req.method != "POST" || req.path != "/cues" {
            return Response::new(404, "");
        }
        let body: serde_json::Value = serde_json::from_str(&req.body).unwrap_or_default();
        if body["text"].as_str().unwrap_or("").is_empty() {
            Response::new(422, r#"{"error":"text is empty"}"#)
        } else {
            Response::new(
                201,
                format!(r#"{{"id":{}}}"#, body["start_ms"].as_u64().unwrap_or(0) + 1),
            )
        }
    })
}

#[tokio::test]
async fn created_and_rejected() {
    let base = server();
    let c = Client::new();
    let ok = add_cue(
        &c,
        &base,
        &NewCue {
            start_ms: 41,
            text: "Hi".into(),
        },
    )
    .await
    .unwrap();
    assert_eq!(ok, 42);
    let err = add_cue(
        &c,
        &base,
        &NewCue {
            start_ms: 1,
            text: String::new(),
        },
    )
    .await
    .unwrap_err();
    assert!(
        matches!(&err, ApiError::Rejected(m) if m == "text is empty"),
        "{err}"
    );
    let err = add_cue(
        &c,
        &format!("{base}/nope"),
        &NewCue {
            start_ms: 1,
            text: "x".into(),
        },
    )
    .await
    .unwrap_err();
    assert!(matches!(err, ApiError::Network(_)));
}
