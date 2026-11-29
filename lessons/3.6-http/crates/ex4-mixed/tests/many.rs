use http_mixed::{FetchError, Track, fetch_many};
use std::time::{Duration, Instant};
use testkit::http::{Response, serve};

fn server() -> String {
    serve(|req| {
        let id = req.path.trim_start_matches("/tracks/");
        match id {
            "slow" => Response {
                status: 200,
                body: r#"{"id":"slow","cues":1}"#.into(),
                delay: Duration::from_secs(3),
            },
            "missing" => Response::new(404, ""),
            "broken" => Response::new(500, ""),
            _ => Response {
                status: 200,
                body: format!(r#"{{"id":"{id}","cues":{}}}"#, id.len()),
                delay: Duration::from_millis(300),
            },
        }
    })
}

#[tokio::test]
async fn concurrent_in_order() {
    let base = server();
    let start = Instant::now();
    let out = fetch_many(&base, &["en", "deu", "fr", "it", "es"]).await;
    assert!(
        start.elapsed() < Duration::from_millis(1_000),
        "took {:?}: fetch at the same time",
        start.elapsed()
    );
    let ids: Vec<String> = out.into_iter().map(|r| r.unwrap().id).collect();
    assert_eq!(ids, ["en", "deu", "fr", "it", "es"]);
}

#[tokio::test]
async fn each_failure_kind() {
    let base = server();
    let out = fetch_many(&base, &["slow", "missing", "broken", "ok"]).await;
    assert!(matches!(out[0], Err(FetchError::Timeout)), "{:?}", out[0]);
    assert!(matches!(out[1], Err(FetchError::NotFound)));
    assert!(matches!(out[2], Err(FetchError::Network(_))));
    assert_eq!(
        out[3].as_ref().unwrap(),
        &Track {
            id: "ok".into(),
            cues: 2
        }
    );
    assert!(fetch_many(&base, &[]).await.is_empty());
}
