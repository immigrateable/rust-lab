use testkit::http::{Response, serve};
use variant::{ApiError, get_cues};

fn base_with(status: u16, body: &'static str) -> String {
    serve(move |_| Response::new(status, body))
}

#[tokio::test]
async fn statuses() {
    let c = reqwest::Client::new();
    assert_eq!(
        get_cues(&c, &base_with(200, r#"["a","b"]"#)).await.unwrap(),
        ["a", "b"]
    );
    assert!(matches!(
        get_cues(&c, &base_with(401, "")).await,
        Err(ApiError::Unauthorized)
    ));
    assert!(matches!(
        get_cues(&c, &base_with(404, "")).await,
        Err(ApiError::NotFound)
    ));
    assert!(matches!(
        get_cues(&c, &base_with(503, "")).await,
        Err(ApiError::Server(503))
    ));
    assert!(matches!(
        get_cues(&c, &base_with(500, "")).await,
        Err(ApiError::Server(500))
    ));
    assert!(matches!(
        get_cues(&c, &base_with(418, "")).await,
        Err(ApiError::Unexpected(418))
    ));
    assert!(matches!(
        get_cues(&c, &base_with(200, "nope")).await,
        Err(ApiError::Network(_))
    ));
}
