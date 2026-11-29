//! Prove 3.6 (variant f)

/// Retries 503 answers, at most `tries` requests in all (at least 1). Other statuses are not
/// retried: 200 gives the body, anything else is an Err.
pub async fn get_with_retry(
    client: &reqwest::Client,
    url: &str,
    tries: u32,
) -> Result<String, reqwest::Error> {
    let _ = client;
    todo!("{url} {tries}")
}
