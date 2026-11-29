//! 3.6-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then a confusing error for rejected cues.

use reqwest::{Client, StatusCode};
use serde::Deserialize;
use thiserror::Error;

#[derive(Debug)]
pub struct NewCue {
    pub start_ms: u64,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct Created {
    pub id: u64,
}

/// The body of a 422 answer.
#[derive(Debug, Deserialize)]
struct Problem {
    error: String,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("network: {0}")]
    Network(#[from] reqwest::Error),
    #[error("rejected: {0}")]
    Rejected(String),
}

/// POSTs the cue as JSON to {base}/cues. 201 gives the new id; 422 gives Rejected with the
/// server's message.
pub async fn add_cue(client: &Client, base: &str, cue: &NewCue) -> Result<u64, ApiError> {
    let res = client.post(format!("{base}/cues")).json(cue).send().await?;
    let _ = (
        StatusCode::OK,
        Problem {
            error: String::new(),
        }
        .error,
    );
    let created: Created = res.json().await?;
    Ok(created.id)
}
