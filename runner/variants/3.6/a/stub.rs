//! Prove 3.6 (variant a)

use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Track {
    pub id: String,
    pub lang: String,
}

pub async fn tracks_in(
    client: &reqwest::Client,
    base: &str,
    lang: &str,
) -> Result<Vec<Track>, reqwest::Error> {
    let _ = client;
    todo!("{base} {lang}")
}
