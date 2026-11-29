use std::time::{Duration, Instant};
use testkit::http::{Response, serve};
use variant::{FetchError, fetch_text};

#[tokio::test]
async fn timeouts_and_others() {
    let base = serve(|req| match req.path.as_str() {
        "/fast" => Response::new(200, "hello"),
        "/slow" => Response {
            status: 200,
            body: "late".into(),
            delay: Duration::from_secs(3),
        },
        _ => Response::new(404, ""),
    });
    assert_eq!(
        fetch_text(&format!("{base}/fast")).await,
        Ok("hello".to_string())
    );
    let start = Instant::now();
    assert_eq!(
        fetch_text(&format!("{base}/slow")).await,
        Err(FetchError::Timeout)
    );
    assert!(start.elapsed() < Duration::from_secs(2));
    assert!(matches!(
        fetch_text(&format!("{base}/nope")).await,
        Err(FetchError::Other(_))
    ));
}
