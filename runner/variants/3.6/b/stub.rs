//! Prove 3.6 (variant b)

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct NewCue<'a> {
    pub start_ms: u64,
    pub text: &'a str,
}

#[derive(Deserialize)]
pub struct Created {
    pub id: u64,
}

pub async fn create(
    client: &reqwest::Client,
    base: &str,
    cue: &NewCue<'_>,
) -> Result<u64, reqwest::Error> {
    let _ = (client, cue.text);
    todo!("{base}")
}
