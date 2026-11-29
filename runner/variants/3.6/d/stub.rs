//! Prove 3.6 (variant d)

/// Every item from GET {base}/cues?page=N, following `next` until it is null.
pub async fn all_cues(client: &reqwest::Client, base: &str) -> Result<Vec<String>, reqwest::Error> {
    let _ = client;
    todo!("{base}")
}
