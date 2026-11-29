//! 3.6-ex1 · Parsons problem
//!
//! Put these lines inside `fetch_cues` in the right order.
//!
//! ```text
//!     let cues = res.json::<Vec<Cue>>().await?;
//!     let res = reqwest::get(url).await?;
//!     Ok(cues)
//!     let url = format!("{base}/cues");
//!     let res = res.error_for_status()?;
//! ```

use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Cue {
    pub ms: u64,
    pub text: String,
}

/// The cues at `{base}/cues`. Network errors and error statuses come back as Err.
pub async fn fetch_cues(base: &str) -> Result<Vec<Cue>, reqwest::Error> {
    todo!("arrange the lines above: {base}")
}
