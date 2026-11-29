use testkit::http::{Response, serve};
use variant::all_cues;

#[tokio::test]
async fn follows_pages() {
    let base = serve(|req| match req.path.as_str() {
        "/cues?page=1" => Response::new(200, r#"{"items":["a","b"],"next":2}"#),
        "/cues?page=2" => Response::new(200, r#"{"items":[],"next":5}"#),
        "/cues?page=5" => Response::new(200, r#"{"items":["c"],"next":null}"#),
        _ => Response::new(404, ""),
    });
    let c = reqwest::Client::new();
    assert_eq!(all_cues(&c, &base).await.unwrap(), ["a", "b", "c"]);
    let broken = serve(|req| match req.path.as_str() {
        "/cues?page=1" => Response::new(200, r#"{"items":["a"],"next":9}"#),
        _ => Response::new(500, ""),
    });
    assert!(all_cues(&c, &broken).await.is_err());
}
