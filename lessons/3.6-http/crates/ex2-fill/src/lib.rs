//! 3.6-ex2 · Fill the gap: an error enum for an API
//!
//! This doesn't compile until you fill in the three `___`.

use reqwest::Client;
use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Track {
    pub id: String,
    pub lang: String,
    pub cues: usize,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("network: {0}")]
    Network(#[___] reqwest::Error),
    #[error("track {0} not found")]
    NotFound(String),
    #[error("server answered {0}")]
    Status(u16),
}

/// GET {base}/tracks/{id}: 200 gives the Track, 404 NotFound, anything else Status.
pub async fn get_track(client: &Client, base: &str, id: &str) -> Result<Track, ApiError> {
    let res = client.get(format!("{base}/tracks/{id}")).send().await?;
    match res.status().___() {
        200 => Ok(res.json().await?),
        404 => Err(ApiError::NotFound(id.to_string())),
        code => Err(ApiError::___(code)),
    }
}
