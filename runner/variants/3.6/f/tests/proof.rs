use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use testkit::http::{Response, serve};
use variant::get_with_retry;

fn flaky(fail_first: u32, status: u16) -> (String, Arc<AtomicU32>) {
    let calls = Arc::new(AtomicU32::new(0));
    let c = Arc::clone(&calls);
    let base = serve(move |_| {
        if c.fetch_add(1, Ordering::SeqCst) < fail_first {
            Response::new(status, "")
        } else {
            Response::new(200, "ok")
        }
    });
    (base, calls)
}

#[tokio::test]
async fn retries_503_only() {
    let client = reqwest::Client::new();
    let (base, calls) = flaky(2, 503);
    assert_eq!(get_with_retry(&client, &base, 3).await.unwrap(), "ok");
    assert_eq!(calls.load(Ordering::SeqCst), 3);

    let (base, calls) = flaky(5, 503);
    assert!(get_with_retry(&client, &base, 3).await.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 3);

    let (base, calls) = flaky(1, 404);
    assert!(get_with_retry(&client, &base, 3).await.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let (base, calls) = flaky(1, 503);
    assert!(get_with_retry(&client, &base, 0).await.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
