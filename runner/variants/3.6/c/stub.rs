//! Prove 3.6 (variant c)

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("log in first")]
    Unauthorized,
    #[error("not found")]
    NotFound,
    #[error("server error {0}")]
    Server(u16),
    #[error("unexpected status {0}")]
    Unexpected(u16),
    #[error("network: {0}")]
    Network(#[from] reqwest::Error),
}

/// GET {base}/cues, a JSON array of strings.
pub async fn get_cues(client: &reqwest::Client, base: &str) -> Result<Vec<String>, ApiError> {
    let _ = client;
    todo!("{base}")
}
