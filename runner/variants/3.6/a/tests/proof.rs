use testkit::http::{Response, serve};
use variant::{Track, tracks_in};

#[tokio::test]
async fn query_is_encoded() {
    let base = serve(|req| match req.path.as_str() {
        "/tracks?lang=en" => Response::new(200, r#"[{"id":"1","lang":"en"}]"#),
        "/tracks?lang=pt+BR" | "/tracks?lang=pt%20BR" => {
            Response::new(200, r#"[{"id":"2","lang":"pt BR"}]"#)
        }
        "/tracks?lang=xx" => Response::new(200, "[]"),
        _ => Response::new(400, ""),
    });
    let c = reqwest::Client::new();
    assert_eq!(
        tracks_in(&c, &base, "en").await.unwrap(),
        [Track {
            id: "1".into(),
            lang: "en".into()
        }]
    );
    assert_eq!(tracks_in(&c, &base, "pt BR").await.unwrap()[0].id, "2");
    assert!(tracks_in(&c, &base, "xx").await.unwrap().is_empty());
    assert!(tracks_in(&c, &base, "a&b").await.is_err());
}
