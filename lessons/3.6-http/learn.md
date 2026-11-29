# 3.6 HTTP with reqwest, and error design

**TL;DR:** reqwest is Rust's `fetch`. Make one `Client`, build requests (`get`, `post().json(&body)`, `.query(..)`), `.send().await`, then decide what the status means and parse the body with `.json::<T>()`. A 404 is a successful request with a 404 status, not an Err. Design your own error enum for what callers care about (not found, rejected, network, timeout) and convert library errors into it with `#[from]`.

## The idea

| JavaScript | Rust (reqwest) |
| --- | --- |
| `await fetch(url)` | `client.get(url).send().await?` |
| `res.ok`, `res.status` | `res.status().is_success()`, `res.status().as_u16()` |
| `await res.json()` | `res.json::<T>().await?`: typed, fails on a wrong shape |
| `fetch(url, {method: 'POST', body: JSON.stringify(x)})` | `client.post(url).json(&x).send().await?` |
| `AbortSignal.timeout(5000)` | `Client::builder().timeout(Duration::from_secs(5))` |
| `catch (e)` on anything | an `ApiError` enum with exactly the cases callers handle |

Cargo.toml: `reqwest = { version = "0.12", features = ["json"] }` (this course turns off TLS with `default-features = false`, because tests talk to a local server).

## Worked example

```rust
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Deserialize)]
pub struct Track {
    pub id: String,
    pub lang: String,
}

#[derive(Serialize)]
pub struct NewTrack<'a> {
    pub lang: &'a str,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("network: {0}")]
    Network(#[from] reqwest::Error),
    #[error("track {0} not found")]
    NotFound(String),
    #[error("server answered {0}")]
    Status(u16),
}

pub async fn get_track(client: &Client, base: &str, id: &str) -> Result<Track, ApiError> {
    let res = client.get(format!("{base}/tracks/{id}")).send().await?;
    match res.status() {
        StatusCode::OK => Ok(res.json().await?),
        StatusCode::NOT_FOUND => Err(ApiError::NotFound(id.to_string())),
        other => Err(ApiError::Status(other.as_u16())),
    }
}

pub async fn create_track(client: &Client, base: &str, lang: &str) -> Result<Track, ApiError> {
    let res = client
        .post(format!("{base}/tracks"))
        .json(&NewTrack { lang })
        .send()
        .await?
        .error_for_status()?; // any 4xx/5xx becomes Network(..) here: fine when you don't care which
    Ok(res.json().await?)
}

#[tokio::main]
async fn main() -> Result<(), ApiError> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;
    let t = get_track(&client, "http://localhost:8080", "42").await?;
    println!("{} ({})", t.id, t.lang);
    Ok(())
}
```

<!-- second-example -->
Pages, query strings and retries:

```rust
use reqwest::Client;
use serde::Deserialize;

#[derive(Deserialize)]
struct Page {
    items: Vec<String>,
    next: Option<u32>,
}

pub async fn all_items(client: &Client, base: &str) -> Result<Vec<String>, reqwest::Error> {
    let mut out = Vec::new();
    let mut page = Some(1);
    while let Some(n) = page {
        let p: Page = client
            .get(format!("{base}/items"))
            .query(&[("page", n)])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        out.extend(p.items);
        page = p.next;
    }
    Ok(out)
}

/// Retries 503 up to 3 tries in all; other answers come back at once.
pub async fn get_text(client: &Client, url: &str) -> Result<String, reqwest::Error> {
    let mut tries = 0;
    loop {
        tries += 1;
        let res = client.get(url).send().await?;
        if res.status() == reqwest::StatusCode::SERVICE_UNAVAILABLE && tries < 3 {
            continue;
        }
        return res.error_for_status()?.text().await;
    }
}
```

The course's tests start a tiny local server (`testkit::http::serve`) that answers each request with the status and body the test wants, so nothing touches the internet.
