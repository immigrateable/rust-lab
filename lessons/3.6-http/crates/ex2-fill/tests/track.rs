use http_fill::{ApiError, Track, get_track};
use reqwest::Client;
use testkit::http::{Response, serve};

fn server() -> String {
    serve(|req| match req.path.as_str() {
        "/tracks/en" => Response::new(200, r#"{"id":"en","lang":"English","cues":12}"#),
        "/tracks/bad" => Response::new(200, "not json"),
        "/tracks/boom" => Response::new(503, ""),
        _ => Response::new(404, ""),
    })
}

#[tokio::test]
async fn cases() {
    let base = server();
    let c = Client::new();
    assert_eq!(
        get_track(&c, &base, "en").await.unwrap(),
        Track {
            id: "en".into(),
            lang: "English".into(),
            cues: 12
        }
    );
    assert!(matches!(get_track(&c, &base, "xx").await, Err(ApiError::NotFound(id)) if id == "xx"));
    assert!(matches!(
        get_track(&c, &base, "boom").await,
        Err(ApiError::Status(503))
    ));
    assert!(matches!(
        get_track(&c, &base, "bad").await,
        Err(ApiError::Network(_))
    ));
    assert!(matches!(
        get_track(&c, "http://127.0.0.1:1", "en").await,
        Err(ApiError::Network(_))
    ));
}
