//! 3.6-ex4 · Mixed: many requests at once

use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Track {
    pub id: String,
    pub cues: usize,
}

#[derive(Debug, Error)]
pub enum FetchError {
    #[error("timed out")]
    Timeout,
    #[error("not found")]
    NotFound,
    #[error("network: {0}")]
    Network(reqwest::Error),
}

/// GET {base}/tracks/{id} for every id at the same time, with a 1-second limit per request.
/// One Result per id, in input order: 200 is the Track, 404 NotFound, a timeout Timeout,
/// anything else Network.
pub async fn fetch_many(base: &str, ids: &[&str]) -> Vec<Result<Track, FetchError>> {
    todo!("{base} {ids:?}")
}
