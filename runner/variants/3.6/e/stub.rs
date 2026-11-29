//! Prove 3.6 (variant e)

#[derive(Debug, PartialEq)]
pub enum FetchError {
    Timeout,
    Other(String),
}

/// The body of GET `url` as text, waiting at most 300 ms.
pub async fn fetch_text(url: &str) -> Result<String, FetchError> {
    todo!("{url}")
}
